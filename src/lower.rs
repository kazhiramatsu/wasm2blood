//! Wasm function body -> IR.
//!
//! The operand stack is simulated at translation time. Each entry is an expression that has not been emitted
//! yet; it is *spilled* into the variable of its stack height ("slot") only when something could change its
//! value or when control flow merges. Slots are shared by height, so a function needs few variables.

use crate::{
    ir::{Arena, Id, Label, List, MIN_BYTE_CASES, Node, Op, Ty, recycle, split},
    module::Module,
    reader::{Reader, Unsupported, unsupported},
};
use std::mem::take;

/// Expressions deeper than this are spilled, which keeps Blood's parser well inside its nesting limit.
const MAX_EXPR_DEPTH: u8 = 10;
/// Stop turning jumps into nested `if`s beyond this statement depth. Blood 0.0.26 accepts 93 nested `if`s.
const MAX_IF_DEPTH: u32 = 40;

pub struct Function<'f, 'b> {
    pub body: List<'f>,
    /// Parameters, then declared locals.
    pub locals: &'b [Ty],
    pub params: usize,
    pub result: Option<Ty>,
}

/// What evaluating an expression depends on. Locals and slots are 64-bit Bloom sets: a false match only
/// costs an extra spill.
#[derive(Clone, Copy, Default)]
struct Deps {
    locals: u64,
    slots: u64,
    /// Reads memory or a global, or may trap: must not move across a side effect.
    memory: bool,
}

impl Deps {
    fn union(self, other: Deps) -> Deps {
        Deps { locals: self.locals | other.locals, slots: self.slots | other.slots, memory: self.memory | other.memory }
    }
}

fn bit(index: u32) -> u64 {
    1 << (index & 63)
}

#[derive(Clone, Copy)]
struct Operand<'f> {
    id: Id<'f>,
    ty: Ty,
    deps: Deps,
    depth: u8,
    constant: bool,
}

#[derive(Clone, Copy)]
struct Stmt<'f> {
    id: Id<'f>,
    /// Levels of nested blocks inside this statement.
    height: u32,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Function,
    Block,
    Loop,
    Then,
    Else,
}

struct Frame<'f> {
    kind: Kind,
    label: Label,
    /// Operand stack height at entry; also the slot that receives the result.
    base: usize,
    result: Option<Ty>,
    first_stmt: usize,
    /// Jumps to this label that are still in the IR.
    uses: u32,
    cond: Option<Id<'f>>,
    then: Option<(List<'f>, u32)>,
}

/// Memory that is reused from function to function.
#[derive(Default)]
pub struct Buffers {
    locals: Vec<Ty>,
    stack: Vec<Operand<'static>>,
    stmts: Vec<Stmt<'static>>,
    frames: Vec<Frame<'static>>,
    cases: Vec<(u32, u32)>,
    arms: Vec<Id<'static>>,
}

struct Lower<'f, 'a, 'm> {
    ir: &'a mut Arena<'f>,
    module: &'a Module<'m>,
    locals: &'a [Ty],
    stack: Vec<Operand<'f>>,
    stmts: Vec<Stmt<'f>>,
    frames: Vec<Frame<'f>>,
    cases: Vec<(u32, u32)>,
    arms: Vec<Id<'f>>,
    labels: Label,
}

pub fn lower<'f, 'b>(ir: &mut Arena<'f>, buffers: &'b mut Buffers, module: &Module, func: u32) -> Result<Function<'f, 'b>, Unsupported> {
    let ty = module.func_type(func);
    if ty.unsupported {
        return Err("v128, reference or multi-value signature");
    }
    let mut reader = module.body(func).expect("a defined function");
    let Buffers { locals, stack, stmts, frames, cases, arms } = buffers;
    locals.clear();
    locals.extend(&ty.params);
    for _ in 0..reader.u32()? {
        let count = reader.u32()? as usize;
        let ty = reader.value_type()?;
        if locals.len() + count > 50_000 {
            return Err("too many locals");
        }
        locals.extend(std::iter::repeat_n(ty, count));
    }
    let mut lower = Lower {
        ir,
        module,
        locals,
        stack: recycle(take(stack)),
        stmts: recycle(take(stmts)),
        frames: recycle(take(frames)),
        cases: take(cases),
        arms: recycle(take(arms)),
        labels: 0,
    };
    lower.enter(Kind::Function, ty.result, None);
    let body = lower.run(&mut reader);
    (*stack, *stmts, *frames) = (recycle(lower.stack), recycle(lower.stmts), recycle(lower.frames));
    (*cases, *arms) = (lower.cases, recycle(lower.arms));
    Ok(Function { body: body?, locals, params: ty.params.len(), result: ty.result })
}

impl<'f> Lower<'f, '_, '_> {
    // ---- operand stack ----

    fn push(&mut self, node: Node<'f>, ty: Ty, deps: Deps, depth: u8) {
        let id = self.ir.node(node);
        self.stack.push(Operand { id, ty, deps, depth, constant: false });
        if depth > MAX_EXPR_DEPTH {
            self.spill(self.stack.len() - 1);
        }
    }

    fn push_constant(&mut self, node: Node<'f>, ty: Ty) {
        let id = self.ir.node(node);
        self.stack.push(Operand { id, ty, deps: Deps::default(), depth: 0, constant: true });
    }

    fn push_slot(&mut self, slot: usize, ty: Ty) {
        self.push(Node::Slot(slot as u16, ty), ty, Deps { slots: bit(slot as u32), ..Deps::default() }, 0);
    }

    fn push_local(&mut self, local: u32) {
        self.push(Node::Local(local), self.locals[local as usize], Deps { locals: bit(local), ..Deps::default() }, 0);
    }

    fn pop(&mut self) -> Result<Operand<'f>, Unsupported> {
        let base = self.frames.last().map_or(0, |f| f.base);
        if self.stack.len() <= base { Err("malformed function body") } else { Ok(self.stack.pop().unwrap()) }
    }

    fn unary(&mut self, op: Op, ty: Ty, traps: bool) -> Result<(), Unsupported> {
        let a = self.pop()?;
        let deps = Deps { memory: a.deps.memory | traps, ..a.deps };
        self.push(Node::Unary(op, a.id), ty, deps, a.depth + 1);
        Ok(())
    }

    fn binary(&mut self, op: Op, ty: Ty, traps: bool) -> Result<(), Unsupported> {
        let b = self.pop()?;
        let a = self.pop()?;
        let mut deps = a.deps.union(b.deps);
        deps.memory |= traps;
        self.push(Node::Binary(op, a.id, b.id), ty, deps, a.depth.max(b.depth) + 1);
        Ok(())
    }

    // ---- spilling ----

    /// Emits `slot = value`, first saving entries below that still read the slot's old value.
    fn set_slot(&mut self, slot: usize, ty: Ty, value: Id<'f>) {
        for i in 0..slot.min(self.stack.len()) {
            if self.stack[i].deps.slots & bit(slot as u32) != 0 {
                self.spill(i);
            }
        }
        self.stmt(Node::SetSlot(slot as u16, ty, value));
    }

    fn spill(&mut self, at: usize) {
        let operand = self.stack[at];
        let id = self.ir.node(Node::Slot(at as u16, operand.ty));
        let deps = Deps { slots: bit(at as u32), ..Deps::default() };
        self.stack[at] = Operand { id, deps, depth: 0, constant: false, ..operand };
        if !matches!(self.ir.get(operand.id), Node::Slot(slot, _) if slot as usize == at) {
            self.set_slot(at, operand.ty, operand.id);
        }
    }

    fn spill_where(&mut self, below: usize, test: impl Fn(&Operand) -> bool) {
        for i in 0..below {
            if test(&self.stack[i]) {
                self.spill(i);
            }
        }
    }

    /// Before a side effect: loads, global reads and possible traps must happen first.
    fn spill_memory(&mut self) {
        self.spill_where(self.stack.len(), |e| e.deps.memory);
    }

    // ---- statements ----

    fn stmt(&mut self, node: Node<'f>) {
        self.stmt_of_height(node, 0);
    }

    fn stmt_of_height(&mut self, node: Node<'f>, height: u32) {
        let id = self.ir.node(node);
        self.stmts.push(Stmt { id, height });
    }

    fn take_stmts(&mut self, first: usize) -> (List<'f>, u32) {
        let height = self.stmts[first..].iter().map(|s| s.height).max().unwrap_or(0);
        let list = self.ir.list(self.stmts[first..].iter().map(|s| s.id));
        self.stmts.truncate(first);
        (list, height)
    }

    fn if_stmt(&mut self, cond: Id<'f>, (yes, a): (List<'f>, u32), (no, b): (List<'f>, u32)) {
        self.stmt_of_height(Node::If(cond, yes, no), a.max(b) + 1);
    }

    // ---- control flow ----

    fn enter(&mut self, kind: Kind, result: Option<Ty>, cond: Option<Id<'f>>) {
        let (label, base, first_stmt) = (self.labels, self.stack.len(), self.stmts.len());
        self.labels += 1;
        self.frames.push(Frame { kind, label, base, result, first_stmt, uses: 0, cond, then: None });
    }

    fn frame_index(&self, depth: u32) -> Result<usize, Unsupported> {
        (self.frames.len() - 1).checked_sub(depth as usize).ok_or("malformed function body")
    }

    /// The type carried by a jump to this frame.
    fn carried(&self, frame: usize) -> Option<Ty> {
        let frame = &self.frames[frame];
        if frame.kind == Kind::Loop { None } else { frame.result }
    }

    /// Builds the jump to `depth`. A carried value is read from the top of the stack and stays there.
    fn jump(&mut self, depth: u32) -> Result<Id<'f>, Unsupported> {
        let target = self.frame_index(depth)?;
        let value = match self.carried(target) {
            Some(ty) => {
                let top = self.stack.len().checked_sub(1).ok_or("malformed function body")?;
                self.spill(top);
                Some((top, ty))
            }
            None => None,
        };
        let frame = &mut self.frames[target];
        let (label, base) = (frame.label, frame.base);
        if frame.kind == Kind::Function {
            let node = match value {
                Some((top, ty)) => Node::Return(self.ir.node(Node::Slot(top as u16, ty))),
                None => Node::ReturnVoid,
            };
            return Ok(self.ir.node(node));
        }
        frame.uses += 1;
        let br = self.ir.node(Node::Br(label));
        match value {
            Some((top, ty)) if top != base => {
                let value = self.ir.node(Node::Slot(top as u16, ty));
                let set = self.ir.node(Node::SetSlot(base as u16, ty, value));
                let both = self.ir.list([set, br].into_iter());
                Ok(self.ir.node(Node::Seq(both)))
            }
            _ => Ok(br),
        }
    }

    /// Removes jumps at the end of a region that only lead to its end. Not for loops, where they lead to the start.
    fn strip_trailing_jumps(&mut self, frame: &mut Frame<'f>) {
        while self.stmts.len() > frame.first_stmt && matches!(self.ir.get(self.stmts.last().unwrap().id), Node::Br(label) if label == frame.label) {
            self.stmts.pop();
            frame.uses -= 1;
        }
    }

    /// Rewrites forward jumps out of a block as `if`/`else`:
    /// `br_if L c; rest` becomes `if !c { rest }`, and `if c { a; br L } rest` becomes `if c { a } else { rest }`.
    /// Blood has no labels, so every jump that remains costs a loop, and a flag when it crosses another loop.
    fn structure_jumps(&mut self, frame: &mut Frame<'f>) {
        let mut at = self.stmts.len();
        while at > frame.first_stmt && frame.uses > 0 {
            at -= 1;
            let node = self.ir.get(self.stmts[at].id);
            let exits = match node {
                Node::BrIf(label, _) => label == frame.label,
                Node::If(_, yes, no) => self.ir.items(no).len() == 0 && matches!(self.ir.last(yes), Some(Node::Br(label)) if label == frame.label),
                _ => false,
            };
            let rest = self.stmts[at + 1..].iter().map(|s| s.height).max().unwrap_or(0);
            if !exits || self.frames.len() as u32 + rest >= MAX_IF_DEPTH {
                continue;
            }
            let rest = self.take_stmts(at + 1);
            let height = self.stmts.pop().unwrap().height;
            match node {
                Node::BrIf(_, cond) => {
                    let cond = self.ir.negate(cond);
                    let nothing = (self.ir.empty(), 0);
                    self.if_stmt(cond, rest, nothing);
                }
                Node::If(cond, yes, _) => {
                    self.ir.pop_last(yes);
                    self.if_stmt(cond, (yes, height - 1), rest);
                }
                _ => unreachable!(),
            }
            frame.uses -= 1;
        }
    }

    /// Moves a value left by the fallthrough path into the frame's result slot.
    fn fall_through(&mut self) -> Result<(), Unsupported> {
        let frame = self.frames.last().unwrap();
        if frame.result.is_some() {
            if self.stack.len() != frame.base + 1 {
                return Err("malformed function body");
            }
            self.spill(frame.base);
        }
        Ok(())
    }

    fn end(&mut self, dead: bool) -> Result<(), Unsupported> {
        if !dead {
            self.fall_through()?;
        }
        let mut frame = self.frames.pop().unwrap();
        if frame.kind != Kind::Loop {
            self.strip_trailing_jumps(&mut frame);
        }
        match frame.kind {
            Kind::Function => unreachable!("handled by run"),
            Kind::Block => {
                self.structure_jumps(&mut frame);
                if frame.uses > 0 {
                    let (body, height) = self.take_stmts(frame.first_stmt);
                    self.stmt_of_height(Node::Block(frame.label, body), height + 1);
                }
            }
            Kind::Loop => {
                // A loop nobody continues runs once, so its statements just stay in the parent.
                if frame.uses > 0 {
                    let (body, height) = self.take_stmts(frame.first_stmt);
                    self.stmt_of_height(Node::Loop(frame.label, body), height + 1);
                }
            }
            Kind::Then | Kind::Else => {
                let last = self.take_stmts(frame.first_stmt);
                let nothing = (self.ir.empty(), 0);
                let (yes, no) = frame.then.map_or((last, nothing), |then| (then, last));
                self.if_stmt(frame.cond.unwrap(), yes, no);
                if frame.uses > 0 {
                    let (body, height) = self.take_stmts(self.stmts.len() - 1);
                    self.stmt_of_height(Node::Block(frame.label, body), height + 1);
                }
            }
        }
        self.stack.truncate(frame.base);
        if let Some(ty) = frame.result {
            self.push_slot(frame.base, ty);
        }
        Ok(())
    }

    fn else_(&mut self, dead: bool) -> Result<(), Unsupported> {
        if !dead {
            self.fall_through()?;
        }
        let mut frame = self.frames.pop().unwrap();
        if frame.kind != Kind::Then {
            return Err("malformed function body");
        }
        self.strip_trailing_jumps(&mut frame);
        frame.then = Some(self.take_stmts(frame.first_stmt));
        frame.kind = Kind::Else;
        self.stack.truncate(frame.base);
        self.frames.push(frame);
        Ok(())
    }

    fn block_result(&self, reader: &mut Reader) -> Result<Option<Ty>, Unsupported> {
        let ty = reader.signed()?;
        if ty == -64 {
            return Ok(None);
        }
        if ty < 0 {
            return crate::reader::value_type((ty & 0x7f) as u8).map(Some);
        }
        let ty = self.module.types.get(ty as usize).ok_or("malformed function body")?;
        if ty.unsupported || !ty.params.is_empty() { Err("multi-value block") } else { Ok(ty.result) }
    }

    /// Interpreters often read the byte that they branch on into a local first. If the index is one, or a constant more
    /// or less, and a statement just before gave it a byte, this makes that visible in the index.
    fn byte_index(&mut self, index: Id<'f>) -> Id<'f> {
        let (local, by) = match self.ir.get(index) {
            Node::Binary(op @ (0x6a | 0x6b), local, by) if matches!(self.ir.get(by), Node::I32(_)) => (local, Some((op, by))),
            _ => (index, None),
        };
        let Node::Local(number) = self.ir.get(local) else { return index };
        for stmt in self.stmts[self.frames[self.frames.len() - 1].first_stmt..].iter().rev() {
            match self.ir.get(stmt.id) {
                Node::SetLocal(other, value) if other == number => {
                    if self.ir.byte(value).is_none() {
                        return index;
                    }
                    let mask = self.ir.node(Node::I32(255));
                    let byte = self.ir.node(Node::Binary(0x71, local, mask));
                    return by.map_or(byte, |(op, by)| self.ir.node(Node::Binary(op, byte, by)));
                }
                Node::SetLocal(..) | Node::SetSlot(..) | Node::SetGlobal(..) | Node::Store(..) | Node::Eval(_) | Node::BrIf(..) => {}
                _ => return index,
            }
        }
        index
    }

    fn br_table(&mut self, reader: &mut Reader) -> Result<(), Unsupported> {
        let count = reader.u32()?;
        let mut cases = take(&mut self.cases);
        cases.clear();
        for case in 0..count {
            cases.push((reader.u32()?, case));
        }
        let default = reader.u32()?;
        let mut index = self.pop()?.id;
        self.spill_memory();
        if cases.len() >= MIN_BYTE_CASES {
            index = self.byte_index(index);
        }
        cases.retain(|case| case.0 != default);
        cases.sort_unstable();
        let mut arms = take(&mut self.arms);
        arms.clear();
        for group in cases.chunk_by(|a, b| a.0 == b.0) {
            for &(_, case) in group {
                arms.push(self.ir.node(Node::I32(case as i32)));
            }
            arms.push(self.jump(group[0].0)?);
        }
        arms.push(self.jump(default)?);
        let list = self.ir.list(arms.iter().copied());
        self.stmt_of_height(Node::BrTable(index, list), 2);
        (self.cases, self.arms) = (cases, arms);
        Ok(())
    }

    fn br_if(&mut self, depth: u32) -> Result<(), Unsupported> {
        let cond = self.pop()?.id;
        self.spill_memory();
        let target = self.frame_index(depth)?;
        if self.carried(target).is_none() && self.frames[target].kind != Kind::Function {
            self.frames[target].uses += 1;
            self.stmt_of_height(Node::BrIf(self.frames[target].label, cond), 1);
            return Ok(());
        }
        let jump = self.jump(depth)?;
        let yes = (self.ir.list([jump].into_iter()), 0);
        let no = (self.ir.empty(), 0);
        self.if_stmt(cond, yes, no);
        Ok(())
    }

    fn call(&mut self, func: Option<u32>, ty: u32) -> Result<(), Unsupported> {
        let index = if func.is_none() { Some(self.pop()?.id) } else { None };
        let sig = &self.module.types[ty as usize];
        if sig.unsupported {
            return Err("v128, reference or multi-value signature");
        }
        let first = self.stack.len().checked_sub(sig.params.len()).ok_or("malformed function body")?;
        self.spill_where(first, |e| e.deps.memory);
        let args = self.ir.list(self.stack[first..].iter().map(|e| e.id));
        self.stack.truncate(first);
        let call = self.ir.node(match (func, index) {
            (Some(func), _) => Node::Call(func, args),
            (None, Some(index)) => Node::CallIndirect(ty, index, args),
            _ => unreachable!(),
        });
        match sig.result {
            Some(ty) => {
                self.set_slot(first, ty, call);
                self.push_slot(first, ty);
            }
            None => self.stmt(Node::Eval(call)),
        }
        Ok(())
    }

    /// `s0 = f(); l1 = s0` -> `l1 = f()`, where `value` was popped, so that nothing else reads its slot.
    fn unspill(&mut self, value: Id<'f>) -> Id<'f> {
        if let (Node::Slot(slot, _), Some(last)) = (self.ir.get(value), self.stmts[self.frames.last().unwrap().first_stmt..].last())
            && let Node::SetSlot(set, _, inner) = self.ir.get(last.id)
            && set == slot
        {
            self.stmts.pop();
            return inner;
        }
        value
    }

    fn set_local(&mut self, local: u32) -> Result<(), Unsupported> {
        if local as usize >= self.locals.len() {
            return Err("malformed function body");
        }
        let value = self.pop()?.id;
        self.spill_where(self.stack.len(), |e| e.deps.locals & bit(local) != 0);
        let value = self.unspill(value);
        self.stmt(Node::SetLocal(local, value));
        Ok(())
    }

    fn select(&mut self) -> Result<(), Unsupported> {
        let cond = self.pop()?;
        let top = self.stack.len();
        if top < 2 {
            return Err("malformed function body");
        }
        // Wasm evaluates both sides; Blood's `if` would skip a trap in the one not taken.
        for i in top - 2..top {
            if self.stack[i].deps.memory {
                self.spill(i);
            }
        }
        let no = self.pop()?;
        let yes = self.pop()?;
        let deps = cond.deps.union(yes.deps).union(no.deps);
        let depth = cond.depth.max(yes.depth).max(no.depth) + 1;
        self.push(Node::Select { cond: cond.id, yes: yes.id, no: no.id }, yes.ty, deps, depth);
        Ok(())
    }

    // ---- main loop ----

    fn run(&mut self, r: &mut Reader) -> Result<List<'f>, Unsupported> {
        loop {
            let op = r.byte()?;
            // Set when the statement just emitted never falls through.
            let mut dead = false;
            match op {
                0x00 => {
                    self.spill_memory();
                    self.stmt(Node::Trap);
                    dead = true;
                }
                0x01 => {}
                0x02 | 0x03 => {
                    let result = self.block_result(r)?;
                    self.spill_where(self.stack.len(), |e| !e.constant);
                    self.enter(if op == 2 { Kind::Block } else { Kind::Loop }, result, None);
                }
                0x04 => {
                    let result = self.block_result(r)?;
                    let cond = self.pop()?.id;
                    self.spill_where(self.stack.len(), |e| !e.constant);
                    self.enter(Kind::Then, result, Some(cond));
                }
                0x05 => self.else_(false)?,
                0x0b if self.frames.len() == 1 => return self.finish(false),
                0x0b => self.end(false)?,
                0x0c => {
                    let depth = r.u32()?;
                    self.spill_memory();
                    let id = self.jump(depth)?;
                    self.stmts.push(Stmt { id, height: 0 });
                    dead = true;
                }
                0x0d => self.br_if(r.u32()?)?,
                0x0e => {
                    self.br_table(r)?;
                    dead = true;
                }
                0x0f => {
                    if self.frames[0].result.is_some() {
                        let value = self.pop()?.id;
                        self.spill_memory();
                        let value = self.unspill(value);
                        self.stmt(Node::Return(value));
                    } else {
                        self.spill_memory();
                        self.stmt(Node::ReturnVoid);
                    }
                    dead = true;
                }
                0x10 => {
                    let func = r.u32()?;
                    let ty = *self.module.funcs.get(func as usize).ok_or("malformed function body")?;
                    self.call(Some(func), ty)?;
                }
                0x11 => {
                    let ty = *self.module.canonical.get(r.u32()? as usize).ok_or("malformed function body")?;
                    r.u32()?;
                    self.call(None, ty)?;
                }
                0x1a => {
                    // Only a dropped expression that may trap still has to run.
                    let value = self.pop()?;
                    if value.deps.memory {
                        self.set_slot(self.stack.len(), value.ty, value.id);
                    }
                }
                0x1b => self.select()?,
                0x1c => {
                    r.skip_immediates(op)?;
                    self.select()?;
                }
                0x20..=0x22 => {
                    let local = r.u32()?;
                    if op != 0x20 {
                        self.set_local(local)?;
                    }
                    if op != 0x21 {
                        if local as usize >= self.locals.len() {
                            return Err("malformed function body");
                        }
                        self.push_local(local);
                    }
                }
                0x23 => {
                    let global = r.u32()?;
                    let ty = self.module.globals.get(global as usize).ok_or("malformed function body")?.ty;
                    self.push(Node::Global(global), ty, Deps { memory: true, ..Deps::default() }, 0);
                }
                0x24 => {
                    let global = r.u32()?;
                    let value = self.pop()?.id;
                    self.spill_memory();
                    self.stmt(Node::SetGlobal(global, value));
                }
                0x28..=0x35 => {
                    let offset = r.memarg()?;
                    let address = self.pop()?;
                    let ty = match op {
                        0x28 | 0x2c..=0x2f => Ty::I32,
                        0x2a => Ty::F32,
                        0x2b => Ty::F64,
                        _ => Ty::I64,
                    };
                    let deps = Deps { memory: true, ..address.deps };
                    self.push(Node::Load(op, offset, address.id), ty, deps, address.depth + 1);
                }
                0x36..=0x3e => {
                    let offset = r.memarg()?;
                    let value = self.pop()?.id;
                    let address = self.pop()?.id;
                    self.spill_memory();
                    self.stmt(Node::Store(op, offset, address, value));
                }
                0x3f => {
                    r.byte()?;
                    self.push(Node::MemSize, Ty::I32, Deps { memory: true, ..Deps::default() }, 0);
                }
                0x40 => {
                    r.byte()?;
                    let pages = self.pop()?.id;
                    self.spill_memory();
                    let slot = self.stack.len();
                    let grow = self.ir.node(Node::MemGrow(pages));
                    self.set_slot(slot, Ty::I32, grow);
                    self.push_slot(slot, Ty::I32);
                }
                0x41 => {
                    let value = r.signed()? as i32;
                    self.push_constant(Node::I32(value), Ty::I32);
                }
                0x42 => {
                    let value = r.signed()?;
                    self.push_constant(Node::I64(split(value as u64)), Ty::I64);
                }
                0x43 => {
                    let value = u32::from_le_bytes(r.take()?);
                    self.push_constant(Node::F32(value), Ty::F32);
                }
                0x44 => {
                    let value = u64::from_le_bytes(r.take()?);
                    self.push_constant(Node::F64(split(value)), Ty::F64);
                }
                0x45 | 0x50 => self.unary(op, Ty::I32, false)?,
                0x46..=0x4f | 0x51..=0x66 => self.binary(op, Ty::I32, false)?,
                0x67..=0x69 => self.unary(op, Ty::I32, false)?,
                0x6a..=0x78 => self.binary(op, Ty::I32, matches!(op, 0x6d..=0x70))?,
                0x79..=0x7b => self.unary(op, Ty::I64, false)?,
                0x7c..=0x8a => self.binary(op, Ty::I64, matches!(op, 0x7f..=0x82))?,
                0x8b..=0x91 => self.unary(op, Ty::F32, false)?,
                0x92..=0x98 => self.binary(op, Ty::F32, false)?,
                0x99..=0x9f => self.unary(op, Ty::F64, false)?,
                0xa0..=0xa6 => self.binary(op, Ty::F64, false)?,
                0xa7..=0xc4 => {
                    let ty = match op {
                        0xa7..=0xab | 0xbc | 0xc0 | 0xc1 => Ty::I32,
                        0xb2..=0xb6 | 0xbe => Ty::F32,
                        0xb7..=0xbb | 0xbf => Ty::F64,
                        _ => Ty::I64,
                    };
                    self.unary(op, ty, matches!(op, 0xa8..=0xab | 0xae..=0xb1))?;
                }
                0xfc => match r.u32()? {
                    k @ 0..=7 => self.unary(0xd0 + k as u8, if k < 4 { Ty::I32 } else { Ty::I64 }, false)?,
                    k @ (10 | 11) => {
                        for _ in k..12 {
                            r.byte()?;
                        }
                        let n = self.pop()?.id;
                        let b = self.pop()?.id;
                        let a = self.pop()?.id;
                        self.spill_memory();
                        self.stmt(if k == 10 { Node::MemCopy(a, b, n) } else { Node::MemFill(a, b, n) });
                    }
                    _ => return Err("bulk table or passive segment operation"),
                },
                other => return Err(unsupported(other)),
            }
            // Nothing can jump to the code after an unconditional transfer until the block closes.
            if dead {
                r.skip_dead_code()?;
                match r.byte()? {
                    0x05 => self.else_(true)?,
                    _ if self.frames.len() == 1 => return self.finish(true),
                    _ => self.end(true)?,
                }
            }
        }
    }

    fn finish(&mut self, dead: bool) -> Result<List<'f>, Unsupported> {
        if !dead && self.frames[0].result.is_some() {
            let value = self.pop()?.id;
            let value = self.unspill(value);
            self.stmt(Node::Return(value));
        }
        Ok(self.take_stmts(0).0)
    }
}
