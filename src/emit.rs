//! IR -> Blood source text.
//!
//! Generated names: `x{n}` functions, `f{n}` the same for callers that cannot hand on the memory by value, `ci{t}` indirect calls, `v{n}` locals, `s{n}{type}` slots, `p{n}` parameters.
//! `m` is linear memory and `g` holds the globals and allocator state; both are passed to every function,
//! which measured faster than reaching them through one struct.

use crate::{
    calls::MAX_DIRECT,
    ir::{Arena, Id, Label, List, MIN_BYTE_CASES, Node, Ty, join},
    lower::Function,
    module::{FuncType, Module},
    services::Needs,
    structure::restructure,
    translate::Plan,
};

/// Blood 0.0.27 refuses a function with about 512 variables, less what is nested below them. Variables that share a
/// `let` count once.
const MAX_LETS: usize = 256;
const LET_GROUP: usize = 8;
/// Blood 0.0.27 refuses a `match` arm with more than about 1000 values.
const MAX_CASES: usize = 512;

/// Blood 0.0.27 gives up at 93 nested `if`s or 126 nested `while`s. Costs are scaled so that both reach 372.
const IF_COST: u32 = 4;
const WHILE_COST: u32 = 3;
const MATCH_COST: u32 = 6;
const MAX_COST: u32 = 360;

/// An enclosing `while true` that stands for a block or a loop.
struct Region {
    label: Label,
    is_loop: bool,
    /// A jump from a nested region targets this one, so `br` must be tested after that region.
    hit: bool,
    /// Outermost region that a jump from inside leaves for.
    outermost: usize,
}

/// Buffers that are reused from function to function.
#[derive(Default)]
pub struct Buffers {
    regions: Vec<Region>,
    /// In a state machine: the state that a jump to each enclosing label leads to.
    states: Vec<(Label, u32)>,
    /// Labels inside the statement that `fits` looks at.
    inner: Vec<Label>,
    locals: Vec<bool>,
    slots: Vec<[bool; 4]>,
    variables: Vec<(Variable, Ty)>,
    /// Values of a `br_table` that share the next jump.
    cases: Vec<i32>,
}

struct Emit<'e, 'f, 'm> {
    ir: &'e Arena<'f>,
    plan: &'e Plan<'m>,
    module: &'e Module<'m>,
    func: u32,
    /// What Blood is told about inlining the function.
    inline: &'static str,
    /// The services that the function needs.
    asks: Needs,
    out: &'e mut String,
    buffers: &'e mut Buffers,
    indent: usize,
    cost: u32,
    max_cost: u32,
    /// The cost beyond which the text will not be used.
    give_up: u32,
    uses_flag: bool,
    /// The function reads or writes memory itself, so it holds its own view of it (`m`).
    uses_memory: bool,
    /// How many calls there are.
    calls: u32,
    /// What calls pass on: `m`, or the parameter itself if this function has no use for memory.
    memory: &'static str,
    /// Accesses compare with the current size of the memory.
    strict: bool,
    /// Nothing is below this address; see [`Emit::address`].
    unused: u32,
    /// State machines only: how deep a state may nest, how many states there are, and whether the current one has
    /// already ended with a jump.
    piece: u32,
    states: u32,
    ended: bool,
}

macro_rules! put {
    ($self:ident, $($part:expr),+) => {{ $( $self.out.push_str($part); )+ }};
}

/// Appends one function. If it nests deeper than Blood allows, it is written again with its nesting rebuilt from the
/// control flow, and as a state machine if even that is too deep.
pub fn emit<'f>(ir: &mut Arena<'f>, plan: &Plan, func: u32, function: &Function<'f, '_>, buffers: &mut Buffers, out: &mut String) {
    let options = plan.options;
    let start = out.len();
    // For testing, states are cut as small as they can be.
    let piece = if options.state_machines { WHILE_COST + MATCH_COST } else { MAX_COST };
    let mut body = function.body;
    let mut write = |ir: &Arena<'f>, body, flat| {
        out.truncate(start);
        let mut e = Emit {
            ir,
            plan,
            module: plan.module,
            func,
            inline: match (plan.outlined[func as usize], plan.inlined[func as usize]) {
                (true, _) => "@inline(never) ",
                (_, true) => "@inline(always) ",
                _ => "",
            },
            asks: plan.asks.func(func),
            out,
            buffers,
            indent: 0,
            cost: 0,
            max_cost: 0,
            give_up: if flat { u32::MAX } else { MAX_COST },
            uses_flag: false,
            uses_memory: false,
            calls: 0,
            memory: "w",
            strict: options.strict,
            unused: if options.strict { 0 } else { options.low_memory_unused },
            piece,
            states: 0,
            ended: false,
        };
        e.function(func, function, body, flat);
        e.max_cost <= MAX_COST
    };
    let as_is = !options.state_machines && !options.restructure;
    if as_is && write(ir, body, false) {
        return;
    }
    if let Some(better) = restructure(ir, body) {
        body = better;
        if !options.state_machines && write(ir, body, false) {
            return;
        }
    }
    write(ir, body, true);
}

/// `priv fn f7(mut m: [u8], mut g: G, p0: i32) -> i32 {`, where `memory` is the start of the first parameter. `first` and `last`
/// are more parameters, before and after those of `ty`. `asks`: the services that it needs.
pub fn signature(out: &mut String, (name, index): (&str, Option<u32>), memory: &str, (first, last): (&str, &str), ty: &FuncType, asks: Needs) {
    out.push_str("priv fn ");
    out.push_str(name);
    if let Some(index) = index {
        number(out, index as u64);
    }
    out.push('(');
    out.push_str(memory);
    out.push_str(": [u8], mut g: G");
    out.push_str(first);
    for (i, param) in ty.params.iter().enumerate() {
        out.push_str(", p");
        number(out, i as u64);
        out.push_str(": ");
        out.push_str(param.name());
    }
    out.push_str(last);
    out.push(')');
    if let Some(result) = ty.result {
        out.push_str(" -> ");
        out.push_str(result.name());
    }
    out.push_str(asks.clause());
    out.push_str(" {");
}

/// `f`, which takes the view of the memory like all inlined functions and hands it to `x` by value. Only if anything needs it.
pub fn wrapper(plan: &Plan, func: u32, out: &mut String) {
    if !plan.through_f[func as usize] {
        return;
    }
    let (ty, asks) = (plan.module.func_type(func), plan.asks.func(func));
    out.push_str("@inline(always) ");
    signature(out, ("f", Some(func)), "mut m", ("", ""), ty, asks);
    out.push_str(" x");
    number(out, func as u64);
    out.push_str("(move m, mut g");
    for i in 0..ty.params.len() {
        out.push_str(", p");
        number(out, i as u64);
    }
    out.push_str(") }\n");
}

pub fn number(out: &mut String, mut value: u64) {
    let mut digits = [0u8; 20];
    let mut at = digits.len();
    loop {
        at -= 1;
        digits[at] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    out.push_str(std::str::from_utf8(&digits[at..]).expect("ASCII digits"));
}

impl<'f> Emit<'_, 'f, '_> {
    fn function(&mut self, func: u32, function: &Function<'f, '_>, body: List<'f>, flat: bool) {
        self.buffers.locals.clear();
        self.buffers.locals.resize(function.locals.len(), false);
        self.buffers.slots.clear();
        self.scan_list(body);

        // `x` takes the view of the memory with `move`, which passes its address and length in two registers. With `mut`,
        // it would be the address of a copy on the stack.
        let ty = self.module.func_type(func);
        wrapper(self.plan, func, self.out);
        put!(self, self.inline, "@overflow(wrap)\n");
        signature(self.out, ("x", Some(func)), "move w", ("", ""), ty, self.asks);
        self.indent = 1;
        if self.uses_memory {
            self.memory = "m";
            self.line();
            put!(self, "let m = own(mut w)");
        }
        let (locals, slots) = (&self.buffers.locals, &self.buffers.slots);
        let slots =
            slots.iter().enumerate().flat_map(|(i, used)| Ty::ALL.into_iter().filter(|&ty| used[ty as usize]).map(move |ty| (Variable::Slot(i as u16), ty)));
        let mut variables = std::mem::take(&mut self.buffers.variables);
        variables.clear();
        variables.extend(function.locals.iter().enumerate().filter(|(i, _)| locals[*i]).map(|(i, &ty)| (Variable::Local(i), ty)).chain(slots));
        for group in variables.chunks(if variables.len() > MAX_LETS { LET_GROUP } else { 1 }) {
            self.line();
            put!(self, "let ");
            let start = if group.len() > 1 { "(" } else { "" };
            for (i, &(variable, ty)) in group.iter().enumerate() {
                put!(self, if i == 0 { start } else { ", " });
                match variable {
                    Variable::Local(local) => {
                        put!(self, "v");
                        number(self.out, local as u64);
                    }
                    Variable::Slot(slot) => self.slot(slot, ty),
                }
            }
            put!(self, if group.len() > 1 { ") = " } else { " = " });
            for (i, &(variable, ty)) in group.iter().enumerate() {
                put!(self, if i == 0 { start } else { ", " });
                match variable {
                    Variable::Local(local) if local < function.params => {
                        put!(self, "p");
                        number(self.out, local as u64);
                    }
                    _ => put!(self, ty.zero()),
                }
            }
            put!(self, if group.len() > 1 { ")" } else { "" });
        }
        self.buffers.variables = variables;
        let after_lets = self.out.len();
        if flat {
            self.state_machine(body, function.result.is_some());
        }
        let count = if flat { 0 } else { self.ir.items(body).len() };
        for (i, id) in self.ir.items(body).take(count).enumerate() {
            match self.ir.get(id) {
                Node::Return(value) if i + 1 == count => {
                    self.line();
                    self.value(value);
                }
                _ => self.stmt(id),
            }
        }
        if let Some(ty) = function.result
            && (flat || !matches!(self.ir.last(body), Some(Node::Return(_))))
        {
            self.line();
            put!(self, "assert false");
            self.line();
            put!(self, ty.zero());
        }
        if self.uses_flag {
            self.out.insert_str(after_lets, "\n let br: i32 = 0i32");
        }
        put!(self, "\n}\n");
    }

    // ---- which variables exist ----

    fn scan_list(&mut self, list: List<'f>) {
        let ir = self.ir;
        ir.items(list).for_each(|id| self.scan(id));
    }

    fn scan(&mut self, id: Id<'f>) {
        let node = self.ir.get(id);
        self.uses_memory |= matches!(node, Node::Load(..) | Node::Store(..) | Node::MemCopy(..) | Node::MemFill(..));
        match node {
            Node::Local(local) => self.buffers.locals[local as usize] = true,
            Node::SetLocal(local, a) => {
                self.buffers.locals[local as usize] = true;
                self.scan(a);
            }
            Node::Slot(slot, ty) => self.mark_slot(slot, ty),
            Node::SetSlot(slot, ty, a) => {
                self.mark_slot(slot, ty);
                self.scan(a);
            }
            Node::Unary(_, a) | Node::Load(_, _, a) | Node::MemGrow(a) | Node::SetGlobal(_, a) | Node::Eval(a) | Node::BrIf(_, a) | Node::Return(a) => {
                self.scan(a)
            }
            Node::Binary(_, a, b) | Node::Store(_, _, a, b) => [a, b].into_iter().for_each(|id| self.scan(id)),
            Node::Select { cond: a, yes: b, no: c } | Node::MemCopy(a, b, c) | Node::MemFill(a, b, c) => [a, b, c].into_iter().for_each(|id| self.scan(id)),
            Node::Call(_, list) => {
                self.calls += 1;
                self.scan_list(list);
            }
            Node::Block(_, list) | Node::Loop(_, list) | Node::Seq(list) => self.scan_list(list),
            Node::CallIndirect(_, a, list) | Node::BrTable(a, list) => {
                self.scan(a);
                self.scan_list(list);
            }
            Node::If(cond, yes, no) => {
                self.scan(cond);
                self.scan_list(yes);
                self.scan_list(no);
            }
            Node::I32(_) | Node::I64(_) | Node::F32(_) | Node::F64(_) | Node::Global(_) | Node::MemSize | Node::Br(_) | Node::ReturnVoid | Node::Trap => {}
        }
    }

    fn mark_slot(&mut self, slot: u16, ty: Ty) {
        let slots = &mut self.buffers.slots;
        if slots.len() <= slot as usize {
            slots.resize(slot as usize + 1, [false; 4]);
        }
        slots[slot as usize][ty as usize] = true;
    }

    // ---- text helpers ----

    fn line(&mut self) {
        self.out.push('\n');
        // Deep nesting would otherwise make the text quadratic in the input size.
        for _ in 0..self.indent.min(8) {
            self.out.push(' ');
        }
    }

    fn slot(&mut self, slot: u16, ty: Ty) {
        put!(self, "s");
        number(self.out, slot as u64);
        put!(self, ty.name());
    }

    fn nested(&mut self, cost: u32, body: impl FnOnce(&mut Self)) {
        self.cost += cost;
        self.max_cost = self.max_cost.max(self.cost);
        self.indent += 1;
        body(self);
        self.indent -= 1;
        self.cost -= cost;
        self.line();
        put!(self, "}");
    }

    // ---- expressions ----

    fn is_bool(&self, id: Id<'f>) -> bool {
        matches!(self.ir.get(id), Node::Binary(0x46..=0x4f | 0x51..=0x66, ..) | Node::Unary(0x45 | 0x50, _))
    }

    /// Writes `id != 0` as a Blood `bool`.
    fn cond(&mut self, id: Id<'f>) {
        match self.ir.get(id) {
            Node::Unary(0x45, a) if self.is_bool(a) => {
                put!(self, "!(");
                self.cond(a);
                put!(self, ")");
            }
            Node::Unary(0x45, a) => self.suffix(a, " == 0"),
            Node::Unary(0x50, a) => self.suffix(a, " == 0"),
            Node::Binary(op @ (0x46..=0x4f | 0x51..=0x5a), a, b) => {
                let (index, cast) = if op < 0x50 { (op - 0x46, ".to_u32()") } else { (op - 0x51, ".to_u64()") };
                let cast = if index >= 2 && index % 2 == 1 { cast } else { "" };
                self.suffix(a, cast);
                put!(self, [" == ", " != ", " < ", " < ", " > ", " > ", " <= ", " <= ", " >= ", " >= "][index as usize]);
                self.suffix(b, cast);
            }
            Node::Binary(op @ 0x5b..=0x66, a, b) => self.infix(a, [" == ", " != ", " < ", " > ", " <= ", " >= "][((op - 0x5b) % 6) as usize], b),
            _ => self.suffix(id, " != 0"),
        }
    }

    fn suffix(&mut self, id: Id<'f>, text: &str) {
        self.value(id);
        put!(self, text);
    }

    fn infix(&mut self, a: Id<'f>, op: &str, b: Id<'f>) {
        self.value(a);
        put!(self, op);
        self.value(b);
    }

    /// Calls `x` and hands it the view of the memory, which must not be in use for the arguments any more.
    fn call(&mut self, func: u32, args: List<'f>) {
        let ir = self.ir;
        let early = ir.items(args).any(|arg| self.reads_memory(arg));
        if early {
            put!(self, "{ ");
            for (i, arg) in ir.items(args).enumerate() {
                put!(self, "let a");
                number(self.out, i as u64);
                put!(self, " = ");
                self.value(arg);
                put!(self, "; ");
            }
        }
        put!(self, "x");
        number(self.out, func as u64);
        put!(self, "(move pass(mut ", self.memory, "), mut g");
        if !early {
            return self.args(args);
        }
        for i in 0..ir.items(args).len() {
            put!(self, ", a");
            number(self.out, i as u64);
        }
        put!(self, ") }");
    }

    fn reads_memory(&self, value: Id<'f>) -> bool {
        match self.ir.get(value) {
            Node::Unary(_, a) => self.reads_memory(a),
            Node::Binary(_, a, b) => self.reads_memory(a) || self.reads_memory(b),
            Node::Select { cond, yes, no } => [cond, yes, no].into_iter().any(|id| self.reads_memory(id)),
            Node::I32(_) | Node::I64(_) | Node::F32(_) | Node::F64(_) | Node::Local(_) | Node::Slot(..) | Node::Global(_) | Node::MemSize => false,
            _ => true,
        }
    }

    fn args(&mut self, args: List<'f>) {
        let ir = self.ir;
        for arg in ir.items(args) {
            put!(self, ", ");
            self.value(arg);
        }
        put!(self, ")");
    }

    fn signed(&mut self, value: i64, ty: Ty) {
        let min = if ty == Ty::I32 { i32::MIN as i64 } else { i64::MIN };
        if value == min {
            put!(self, "std.", ty.name(), ".MIN");
        } else if value < 0 {
            put!(self, "(-");
            number(self.out, value.unsigned_abs());
            put!(self, ty.name(), ")");
        } else {
            number(self.out, value as u64);
            put!(self, ty.name());
        }
    }

    fn value(&mut self, id: Id<'f>) {
        match self.ir.get(id) {
            Node::I32(v) => self.signed(v as i64, Ty::I32),
            Node::I64(v) => self.signed(join(v) as i64, Ty::I64),
            Node::F32(v) => {
                put!(self, "std.f32.from_bits(");
                number(self.out, v as u64);
                put!(self, "u32)");
            }
            Node::F64(v) => {
                put!(self, "std.f64.from_bits(");
                number(self.out, join(v));
                put!(self, "u64)");
            }
            Node::Local(local) => {
                put!(self, "v");
                number(self.out, local as u64);
            }
            Node::Slot(slot, ty) => self.slot(slot, ty),
            Node::Global(global) => {
                put!(self, "g.g");
                number(self.out, global as u64);
            }
            Node::MemSize => put!(self, "g.pages"),
            Node::MemGrow(pages) => {
                put!(self, "grow(mut g, ");
                self.suffix(pages, ")");
            }
            Node::Load(op, offset, address) => {
                const LOADS: [&str; 14] =
                    ["ld32", "ld64", "ldf32", "ldf64", "ld8s", "ld8u", "ld16s", "ld16u", "ld8s64", "ld8u64", "ld16s64", "ld16u64", "ld32s64", "ld32u64"];
                put!(self, LOADS[(op - 0x28) as usize], self.pick("_in(m, ", "(m, "));
                self.address(address, offset);
                put!(self, self.pick(", g.pages)", ")"));
            }
            Node::Select { cond, yes, no } => {
                put!(self, "(if ");
                self.cond(cond);
                put!(self, " { ");
                self.suffix(yes, " } else { ");
                self.suffix(no, " })");
            }
            Node::Call(func, args) if func == self.func || func >= self.module.imported() && self.calls <= MAX_DIRECT as u32 => self.call(func, args),
            Node::Call(func, args) => {
                put!(self, "f");
                number(self.out, func as u64);
                put!(self, "(mut ", self.memory, ", mut g");
                self.args(args);
            }
            Node::CallIndirect(ty, index, args) => {
                put!(self, "ci");
                number(self.out, ty as u64);
                put!(self, "(mut ", self.memory, ", mut g, ");
                self.value(index);
                self.args(args);
            }
            Node::Unary(0x45 | 0x50, _) | Node::Binary(0x46..=0x66, ..) => {
                put!(self, "(if ");
                self.cond(id);
                put!(self, " { 1i32 } else { 0i32 })");
            }
            Node::Unary(op, a) => {
                let quiet = self.quiet(op);
                let (before, after) = unary(op);
                put!(self, quiet, before);
                self.suffix(a, after);
                put!(self, if quiet.is_empty() { "" } else { ")" });
            }
            Node::Binary(op, a, b) => {
                let quiet = self.quiet(op);
                put!(self, quiet);
                self.binary(op, a, b);
                put!(self, if quiet.is_empty() { "" } else { ")" });
            }
            _ => unreachable!("a statement in value position"),
        }
    }

    /// LLVM may turn `x * 1.0` into `x`, although the product of a signaling NaN is a quiet one.
    fn quiet(&self, op: u8) -> &'static str {
        match op {
            0x8d..=0x97 | 0xb6 => self.pick("quiet32(", ""),
            0x9b..=0xa5 | 0xbb => self.pick("quiet64(", ""),
            _ => "",
        }
    }

    fn pick(&self, strict: &'static str, normal: &'static str) -> &'static str {
        if self.strict { strict } else { normal }
    }

    /// What a load or store takes as its address and offset.
    ///
    /// Compiled code often adds small numbers to an address: the offset of a field, or an index with few bits. The sum has to
    /// wrap around at 2^32, so the processor cannot do it as part of the access. Where it does wrap around, it ends up below
    /// the number that was added. If nothing is there, no access does that, and such numbers can move to the offset.
    fn address(&mut self, address: Id<'f>, offset: u32) {
        let (mut base, mut most, mut constant) = (address, offset, offset);
        let mut wide = false;
        if let Node::Unary(0xa7, value) = self.ir.get(base) {
            (base, wide) = (value, true);
        }
        // Outer sums first. Two are enough for the element of an array within a struct.
        let (mut parts, mut count) = ([base; 2], 0);
        while most < self.unused {
            let Node::Binary(op @ (0x6a | 0x6b | 0x7c | 0x7d), a, b) = self.ir.get(base) else { break };
            let left = self.unused - most;
            let (rest, small, bound) = if matches!(op, 0x6b | 0x7d) {
                // Compilers add 64 by subtracting -64, which takes a byte less.
                let Some(bound) = self.negated(b, left) else { break };
                (a, b, bound)
            } else {
                match (self.bound(b, left, 8), self.bound(a, left, 8)) {
                    (Some(bound), _) => (a, b, bound),
                    // This one comes after the rest then, which only matters if one of them has an effect that the other sees.
                    (_, Some(bound)) if self.is_plain(a, 8) => (b, a, bound),
                    _ => break,
                }
            };
            if matches!(self.ir.get(small), Node::I32(_) | Node::I64(_)) {
                constant += bound;
            } else if count < parts.len() {
                parts[count] = small;
                count += 1;
            } else {
                break;
            }
            (base, most) = (rest, most + bound);
        }
        if most > offset {
            self.suffix(base, if wide { ".to_i32(), " } else { ", " });
            for i in (0..count).rev() {
                self.suffix(parts[i], if wide { ".to_u64()" } else { ".to_u32().to_u64()" });
                put!(self, if i > 0 { " + " } else { "" });
            }
            if count == 0 || constant > 0 {
                put!(self, if count > 0 { " + " } else { "" });
                number(self.out, constant as u64);
            }
            return;
        }
        // The runtime handles offsets of up to 23 bits without a check, and any offset in strict mode.
        let far = offset >> 23 != 0 && !self.strict;
        if far {
            put!(self, "far(");
        }
        self.suffix(address, ", ");
        number(self.out, offset as u64);
        if far {
            put!(self, "), 0");
        }
    }

    /// The largest value that an integer can have, taken as unsigned, if that is at most `limit`. LLVM has to see it as well.
    fn bound(&self, id: Id<'f>, limit: u32, depth: u32) -> Option<u32> {
        if depth == 0 {
            return None;
        }
        let of = |id| self.bound(id, limit, depth - 1);
        let constant = |id| match self.ir.get(id) {
            Node::I32(v) => Some(v as u32 as u64),
            Node::I64(v) => Some(join(v)),
            _ => None,
        };
        let bound = match self.ir.get(id) {
            Node::I32(_) | Node::I64(_) => constant(id)?,
            // and
            Node::Binary(0x71 | 0x83, a, b) => constant(b).or_else(|| constant(a))?,
            // shl
            Node::Binary(0x74 | 0x86, a, b) => (of(a)? as u64) << constant(b).filter(|&by| by < 32)?,
            // shr_u
            Node::Binary(0x76, _, b) => u32::MAX as u64 >> constant(b).filter(|&by| by < 32)?,
            Node::Binary(0x88, _, b) => u64::MAX >> constant(b).filter(|&by| by < 64)?,
            // add
            Node::Binary(0x6a | 0x7c, a, b) => of(a)? as u64 + of(b)? as u64,
            // i32.wrap_i64, i64.extend_i32_u
            Node::Unary(0xa7 | 0xad, a) => of(a)? as u64,
            Node::Load(0x2d | 0x31, ..) => 0xff,
            Node::Load(0x2f | 0x33, ..) => 0xffff,
            _ => return None,
        };
        (bound <= limit as u64).then_some(bound as u32)
    }

    /// What subtracting a constant adds, if that is at most `limit`.
    fn negated(&self, id: Id<'f>, limit: u32) -> Option<u32> {
        let added = match self.ir.get(id) {
            Node::I32(v) => v.wrapping_neg() as u32 as u64,
            Node::I64(v) => join(v).wrapping_neg(),
            _ => return None,
        };
        (added <= limit as u64).then_some(added as u32)
    }

    /// Whether a value depends on nothing but variables, and has no effect.
    fn is_plain(&self, id: Id<'f>, depth: u32) -> bool {
        depth > 0
            && match self.ir.get(id) {
                Node::I32(_) | Node::I64(_) | Node::Local(_) | Node::Slot(..) => true,
                Node::Unary(0xa7 | 0xad, a) => self.is_plain(a, depth - 1),
                Node::Binary(0x6a | 0x71 | 0x74 | 0x76 | 0x7c | 0x83 | 0x86 | 0x88, a, b) => self.is_plain(a, depth - 1) && self.is_plain(b, depth - 1),
                _ => false,
            }
    }

    fn binary(&mut self, op: u8, a: Id<'f>, b: Id<'f>) {
        if op >= 0x92 {
            let (ty, index) = if op < 0xa0 { ("std.f32.", op - 0x92) } else { ("std.f64.", op - 0xa0) };
            if index < 4 {
                put!(self, "(");
                self.infix(a, [" + ", " - ", " * ", " / "][index as usize], b);
            } else {
                put!(self, ty, ["minimum(", "maximum(", "copysign("][index as usize - 4]);
                self.infix(a, ", ", b);
            }
            return put!(self, ")");
        }
        let wide = op >= 0x7c;
        let (signed, unsigned) = if wide { (".to_i64()", ".to_u64()") } else { (".to_i32()", ".to_u32()") };
        let index = if wide { op - 0x7c } else { op - 0x6a };
        match index {
            // Always traps, but Blood refuses to compile it.
            3..=6 if matches!(self.ir.get(b), Node::I32(0) | Node::I64([0, 0])) => {
                put!(self, if wide { "i64_by_zero(" } else { "i32_by_zero(" });
                self.suffix(a, ")");
            }
            // The smallest number % -1 is 0 in wasm, but an overflow in Blood.
            5 if !matches!(self.ir.get(b), Node::I32(d) if d != -1) && !matches!(self.ir.get(b), Node::I64(d) if d != [u32::MAX; 2]) => {
                put!(self, if wide { "i64_rem_s(" } else { "i32_rem_s(" });
                self.infix(a, ", ", b);
                put!(self, ")");
            }
            4 | 6 | 12 => {
                put!(self, "(");
                self.suffix(a, unsigned);
                put!(
                    self,
                    if index == 4 {
                        " / "
                    } else if index == 6 {
                        " % "
                    } else {
                        " >> "
                    }
                );
                self.suffix(b, unsigned);
                put!(self, ")", signed);
            }
            13 | 14 => {
                self.suffix(a, unsigned);
                put!(self, if index == 13 { ".rotate_left((" } else { ".rotate_right((" });
                self.suffix(b, if wide { " & 63i64)" } else { " & 31i32)" });
                put!(self, unsigned, ")", signed);
            }
            _ => {
                put!(self, "(");
                self.infix(a, [" + ", " - ", " * ", " / ", "", " % ", "", " & ", " | ", " ^ ", " << ", " >> "][index as usize], b);
                put!(self, ")");
            }
        }
    }

    // ---- statements ----

    fn stmts(&mut self, list: List<'f>) {
        for id in self.ir.items(list) {
            // Too deep already, so all this will be written again in another way.
            if self.max_cost > self.give_up {
                return;
            }
            self.stmt(id);
        }
    }

    fn stmt(&mut self, id: Id<'f>) {
        let node = self.ir.get(id);
        if let Node::Seq(list) = node {
            return self.stmts(list);
        }
        self.line();
        match node {
            Node::SetLocal(local, value) => {
                put!(self, "v");
                number(self.out, local as u64);
                put!(self, " = ");
                self.value(value);
            }
            Node::SetSlot(slot, ty, value) => {
                self.slot(slot, ty);
                put!(self, " = ");
                self.value(value);
            }
            Node::SetGlobal(global, value) => {
                put!(self, "g.g");
                number(self.out, global as u64);
                put!(self, " = ");
                self.value(value);
            }
            Node::Eval(value) => self.value(value),
            Node::Store(op, offset, address, value) => {
                const STORES: [&str; 9] = ["st32", "st64", "stf32", "stf64", "st8", "st16", "st8w", "st16w", "st32w"];
                put!(self, STORES[(op - 0x36) as usize], self.pick("_in(mut m, ", "(mut m, "));
                self.address(address, offset);
                put!(self, ", ");
                self.suffix(value, self.pick(", g.pages)", ")"));
            }
            Node::MemCopy(to, from, len) => {
                // Compilers emit 16-byte copies in inner loops, so they get a loop-free version.
                let short = matches!(self.ir.get(len), Node::I32(16)) && !self.strict;
                put!(self, if short { "copy16" } else { self.pick("copy_in", "copy") });
                put!(self, "(mut m, ");
                self.infix(to, ", ", from);
                if !short {
                    put!(self, ", ");
                    self.value(len);
                }
                put!(self, self.pick(", g.pages)", ")"));
            }
            Node::MemFill(to, byte, len) => {
                put!(self, self.pick("fill_in", "fill"), "(mut m, ");
                self.infix(to, ", ", byte);
                put!(self, ", ");
                self.suffix(len, self.pick(", g.pages)", ")"));
            }
            Node::If(cond, yes, no) => {
                put!(self, "if ");
                self.cond(cond);
                put!(self, " {");
                self.nested(IF_COST, |e| e.stmts(yes));
                if self.ir.items(no).len() > 0 {
                    put!(self, " else {");
                    self.nested(IF_COST, |e| e.stmts(no));
                }
            }
            Node::Block(label, body) => self.region(label, false, body),
            Node::Loop(label, body) => self.region(label, true, body),
            Node::Br(label) => self.jump(label),
            Node::BrIf(label, cond) => {
                put!(self, "if ");
                self.cond(cond);
                put!(self, " { ");
                self.jump(label);
                put!(self, " }");
            }
            Node::BrTable(index, arms) => self.br_table(index, arms, |e, id, _| e.stmt(id)),
            Node::Return(value) => {
                put!(self, "return ");
                self.value(value);
            }
            Node::ReturnVoid => put!(self, "return"),
            Node::Trap => put!(self, "assert false"),
            _ => unreachable!("a value in statement position"),
        }
    }

    fn region(&mut self, label: Label, is_loop: bool, body: List<'f>) {
        self.buffers.regions.push(Region { label, is_loop, hit: false, outermost: usize::MAX });
        put!(self, "while true {");
        self.nested(WHILE_COST, |e| {
            e.stmts(body);
            if !matches!(e.ir.last(body), Some(Node::Br(_) | Node::Return(_) | Node::ReturnVoid)) {
                e.line();
                put!(e, "break");
            }
        });
        let outermost = self.buffers.regions.pop().unwrap().outermost;
        let Some(index) = self.buffers.regions.len().checked_sub(1) else { return };
        // A jump that crossed the region just closed has set `br` and left it with `break`.
        let parent = &mut self.buffers.regions[index];
        let (label, is_loop) = (parent.label, parent.is_loop);
        parent.outermost = parent.outermost.min(if outermost < index { outermost } else { usize::MAX });
        if std::mem::take(&mut parent.hit) {
            self.line();
            put!(self, "if br == ");
            number(self.out, label as u64);
            put!(self, if is_loop { " { br = 0; continue }" } else { " { br = 0; break }" });
        }
        if outermost < index {
            self.line();
            put!(self, "if br != 0 { break }");
        }
    }

    fn jump(&mut self, label: Label) {
        let regions = &mut self.buffers.regions;
        let Some(inner) = regions.last_mut() else {
            let at = self.buffers.states.binary_search_by_key(&label, |s| s.0).expect("the target encloses the jump");
            let state = self.buffers.states[at].1;
            self.go(state);
            return put!(self, "; continue");
        };
        if inner.label == label {
            let is_loop = inner.is_loop;
            return put!(self, if is_loop { "continue" } else { "break" });
        }
        let target = regions.binary_search_by_key(&label, |r| r.label).expect("the target encloses the jump");
        regions[target].hit = true;
        let inner = regions.last_mut().unwrap();
        inner.outermost = inner.outermost.min(target);
        self.uses_flag = true;
        put!(self, "br = ");
        number(self.out, label as u64);
        put!(self, "; break");
    }

    // ---- state machines ----

    /// `while true { match pc { 0 => {..} 1 => {..} } }`: every statement that is too deep, or that is left by a jump
    /// from inside a loop of its own, is cut into states. Everything else keeps its structure.
    fn state_machine(&mut self, body: List<'f>, returns: bool) {
        self.line();
        put!(self, "let pc: i32 = 0i32");
        self.line();
        put!(self, "while true {");
        self.nested(WHILE_COST, |e| {
            e.line();
            put!(e, "match pc {");
            e.nested(MATCH_COST, |e| {
                e.states = 1;
                e.open_state(0);
                e.flat_list(body);
                if !e.ended {
                    // Only a function without a result reaches its end this way.
                    e.line();
                    put!(e, if returns { "assert false" } else { "return" });
                }
                e.line();
                put!(e, "}");
                e.line();
                put!(e, "_ => { assert false }");
            });
        });
    }

    fn new_state(&mut self) -> u32 {
        self.states += 1;
        self.states - 1
    }

    fn open_state(&mut self, state: u32) {
        self.line();
        number(self.out, state as u64);
        put!(self, "i32 => {");
        self.ended = false;
    }

    /// Ends the current state, continuing with `next` unless it has jumped already, and starts `state`.
    fn switch_state(&mut self, next: u32, state: u32) {
        if !self.ended {
            self.line();
            self.go(next);
        }
        self.line();
        put!(self, "}");
        self.open_state(state);
    }

    fn go(&mut self, state: u32) {
        put!(self, "pc = ");
        number(self.out, state as u64);
        put!(self, "i32");
    }

    fn flat_list(&mut self, list: List<'f>) {
        let ir = self.ir;
        ir.items(list).for_each(|id| self.flat_stmt(id));
    }

    fn flat_stmt(&mut self, id: Id<'f>) {
        let node = self.ir.get(id);
        if let Node::Seq(list) = node {
            return self.flat_list(list);
        }
        if self.fits(id, WHILE_COST + MATCH_COST) {
            self.ended = matches!(node, Node::Br(_) | Node::Return(_) | Node::ReturnVoid);
            return self.stmt(id);
        }
        match node {
            Node::Block(label, body) => {
                let after = self.new_state();
                self.buffers.states.push((label, after));
                self.flat_list(body);
                self.buffers.states.pop();
                self.switch_state(after, after);
            }
            Node::Loop(label, body) => {
                let head = self.new_state();
                self.switch_state(head, head);
                self.buffers.states.push((label, head));
                self.flat_list(body);
                self.buffers.states.pop();
                let after = self.new_state();
                self.switch_state(after, after);
            }
            Node::If(cond, yes, no) => {
                let (then, after) = (self.new_state(), self.new_state());
                let other = if self.ir.items(no).len() > 0 { self.new_state() } else { after };
                self.line();
                put!(self, "pc = if ");
                self.cond(cond);
                put!(self, " { ");
                number(self.out, then as u64);
                put!(self, "i32 } else { ");
                number(self.out, other as u64);
                put!(self, "i32 }");
                self.ended = true;
                self.switch_state(then, then);
                self.flat_list(yes);
                if other != after {
                    self.switch_state(after, other);
                    self.flat_list(no);
                }
                self.switch_state(after, after);
            }
            Node::BrTable(index, arms) => {
                let after = self.new_state();
                let ir = self.ir;
                let targets = || ir.items(arms).filter(|&id| !matches!(ir.get(id), Node::I32(_)));
                // One state for each arm.
                let first = self.states;
                self.states += targets().count() as u32;
                self.line();
                self.br_table(index, arms, |e, _, arm| {
                    e.line();
                    e.go(first + arm);
                });
                self.ended = true;
                for (state, arm) in (first..).zip(targets()) {
                    self.switch_state(after, state);
                    self.flat_stmt(arm);
                }
                self.switch_state(after, after);
            }
            _ => unreachable!("only nested statements can fail to fit"),
        }
    }

    /// Whether a statement can stay in one piece inside a state.
    fn fits(&mut self, id: Id<'f>, cost: u32) -> bool {
        let ir = self.ir;
        let (more, label, lists) = match ir.get(id) {
            Node::Seq(list) => (0, None, [Some(list), None]),
            Node::If(_, yes, no) => (IF_COST, None, [Some(yes), Some(no)]),
            // Where all arms just jump, the depth of the `match` itself does not matter.
            Node::BrTable(_, arms) => return ir.items(arms).all(|id| self.fits(id, cost + MATCH_COST)),
            Node::Block(label, body) | Node::Loop(label, body) => (WHILE_COST, Some(label), [Some(body), None]),
            // `continue` reaches the state machine only if no loop is in between.
            Node::Br(label) | Node::BrIf(label, _) => return self.buffers.inner.is_empty() || self.buffers.inner.contains(&label),
            _ => return true,
        };
        let cost = cost + more;
        if cost > self.piece {
            return false;
        }
        self.buffers.inner.extend(label);
        let fits = lists.into_iter().flatten().all(|list| ir.items(list).all(|id| self.fits(id, cost)));
        if label.is_some() {
            self.buffers.inner.pop();
        }
        fits
    }

    /// If a jump table over all values of a byte does for this index: the value with that byte, and what the index lacks to it.
    fn byte_table(&self, index: Id<'f>, arms: List<'f>) -> Option<(Id<'f>, i32)> {
        let (value, less) = match self.ir.get(index) {
            Node::Binary(0x6b, value, by) if let Node::I32(by) = self.ir.get(by) => (value, by),
            Node::Binary(0x6a, value, by) if let Node::I32(by) = self.ir.get(by) => (value, by.wrapping_neg()),
            _ => (index, 0),
        };
        let value = self.ir.byte(value)?;
        let cases = self.ir.items(arms).filter(|&id| matches!(self.ir.get(id), Node::I32(case) if (0..256).contains(&case.wrapping_add(less)))).count();
        (cases >= MIN_BYTE_CASES).then_some((value, less))
    }

    fn br_table(&mut self, index: Id<'f>, arms: List<'f>, mut arm: impl FnMut(&mut Self, Id<'f>, u32)) {
        let byte = self.byte_table(index, arms);
        put!(self, "match ");
        match byte {
            Some((value, _)) => self.suffix(value, ".to_u8() {"),
            None => self.suffix(index, " {"),
        }
        self.nested(MATCH_COST, |e| {
            let ir = e.ir;
            let count = ir.items(arms).len();
            let mut cases = std::mem::take(&mut e.buffers.cases);
            cases.clear();
            let mut number_of_arm = 0;
            let mut seen = [false; 256];
            for (i, id) in ir.items(arms).enumerate() {
                if let Node::I32(case) = ir.get(id) {
                    match byte {
                        None => cases.push(case),
                        // The others never come up.
                        Some((_, less)) => {
                            let case = case.wrapping_add(less);
                            if let Some(seen) = seen.get_mut(case as u32 as usize) {
                                *seen = true;
                                cases.push(case);
                            }
                        }
                    }
                    continue;
                }
                let is_default = i + 1 == count;
                if is_default && byte.is_some() {
                    cases.extend((0..256).filter(|&case| !seen[case as usize]));
                }
                for cases in cases.chunks(MAX_CASES) {
                    e.line();
                    for (i, &case) in cases.iter().enumerate() {
                        put!(e, if i == 0 { "" } else { " | " });
                        number(e.out, case as u32 as u64);
                        put!(e, if byte.is_some() { "u8" } else { "i32" });
                    }
                    put!(e, " => {");
                    e.nested(0, |e| arm(e, id, number_of_arm));
                }
                if is_default && byte.is_none() {
                    e.line();
                    put!(e, "_ => {");
                    e.nested(0, |e| arm(e, id, number_of_arm));
                }
                cases.clear();
                number_of_arm += 1;
            }
            e.buffers.cases = cases;
        });
    }
}

#[derive(Clone, Copy)]
enum Variable {
    Local(usize),
    Slot(u16),
}

/// Text before and after the operand.
fn unary(op: u8) -> (&'static str, &'static str) {
    match op {
        0x67 => ("", ".to_u32().leading_zeros().to_i32()"),
        0x68 => ("", ".to_u32().trailing_zeros().to_i32()"),
        0x69 => ("", ".to_u32().popcount().to_i32()"),
        0x79 => ("", ".to_u64().leading_zeros().to_i64()"),
        0x7a => ("", ".to_u64().trailing_zeros().to_i64()"),
        0x7b => ("", ".to_u64().popcount().to_i64()"),
        0x8b => ("std.f32.abs(", ")"),
        // A sign right in front of a number would belong to it: `-1i64.to_f64()` is `(-1i64).to_f64()`.
        0x8c | 0x9a => ("(-(", "))"),
        0x8d => ("std.f32.ceil(", ")"),
        0x8e => ("std.f32.floor(", ")"),
        0x8f => ("std.f32.trunc(", ")"),
        0x90 => ("std.f32.round_ties_even(", ")"),
        0x91 => ("std.f32.sqrt(", ")"),
        0x99 => ("std.f64.abs(", ")"),
        0x9b => ("std.f64.ceil(", ")"),
        0x9c => ("std.f64.floor(", ")"),
        0x9d => ("std.f64.trunc(", ")"),
        0x9e => ("std.f64.round_ties_even(", ")"),
        0x9f => ("std.f64.sqrt(", ")"),
        0xa7 | 0xd0 | 0xd2 => ("", ".to_i32()"),
        0xa8 => ("i32_trunc_f32_s(", ")"),
        0xa9 => ("i32_trunc_f32_u(", ")"),
        0xaa => ("i32_trunc_f64_s(", ")"),
        0xab => ("i32_trunc_f64_u(", ")"),
        0xac | 0xd4 | 0xd6 => ("", ".to_i64()"),
        0xad => ("", ".to_u32().to_i64()"),
        0xae => ("i64_trunc_f32_s(", ")"),
        0xaf => ("i64_trunc_f32_u(", ")"),
        0xb0 => ("i64_trunc_f64_s(", ")"),
        0xb1 => ("i64_trunc_f64_u(", ")"),
        0xb2 | 0xb4 | 0xb6 => ("", ".to_f32()"),
        0xb3 => ("", ".to_u32().to_f32()"),
        0xb5 => ("", ".to_u64().to_f32()"),
        0xb7 | 0xb9 | 0xbb => ("", ".to_f64()"),
        0xb8 => ("", ".to_u32().to_f64()"),
        0xba => ("", ".to_u64().to_f64()"),
        0xbc => ("", ".to_bits().to_i32()"),
        0xbd => ("", ".to_bits().to_i64()"),
        0xbe => ("std.f32.from_bits(", ".to_u32())"),
        0xbf => ("std.f64.from_bits(", ".to_u64())"),
        0xc0 => ("", ".to_i8().to_i32()"),
        0xc1 => ("", ".to_i16().to_i32()"),
        0xc2 => ("", ".to_i8().to_i64()"),
        0xc3 => ("", ".to_i16().to_i64()"),
        0xc4 => ("", ".to_i32().to_i64()"),
        // Blood's float-to-int conversions already saturate and map NaN to 0.
        0xd1 | 0xd3 => ("", ".to_u32().to_i32()"),
        0xd5 | 0xd7 => ("", ".to_u64().to_i64()"),
        _ => unreachable!("not a unary opcode: {op:#x}"),
    }
}
