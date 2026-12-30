//! Finds the large loops of large functions that are better off as functions of their own.
//!
//! In an interpreter or a compressor, C compilers inline everything into one function, with the loops that do the work deep
//! inside. The values that the rest of the function needs later then compete for registers with those of the loop, and LLVM
//! loads some of the loop's values from the stack again and again. In a function of its own, a loop has all registers to itself.

use crate::ir::{Arena, Id, Label, List, Node};
use std::collections::BTreeMap;

/// Wasm bytes that a function has at least before its loops are looked at.
const FUNCTION: usize = 8000;
/// Statements that such a loop has. Entering a smaller one costs more than it saves.
const LOOP: std::ops::RangeInclusive<usize> = 80..=1500;
/// Variables that it needs from outside, and that are needed of it. Each costs a store and a load whenever it is entered.
const READS: usize = 26;
const WRITES: usize = 16;
/// Statements nested deeper than this are never written the way they are.
const MAX_LEVELS: u32 = 120;

/// A set of variables: bits in words that lie in one buffer.
type Word = u64;

/// What a loop shares with the function around it. The variables are numbered as in [`Loops::variable`].
pub struct Loop {
    pub reads: Vec<u32>,
    pub writes: Vec<u32>,
    /// Those that only the loop itself needs.
    pub own: Vec<u32>,
}

/// The loops of one function, by label.
pub type Loops = BTreeMap<Label, Loop>;

/// The number of a slot of a type, behind all locals.
pub fn slot(locals: usize, slot: u16, ty: crate::ir::Ty) -> u32 {
    (locals + usize::from(slot) * 4 + ty as usize) as u32
}

/// What a pass over a statement finds.
#[derive(Default, Clone, Copy)]
struct Found {
    statements: usize,
    /// It returns from the function.
    returns: bool,
}

struct Search<'a, 'f> {
    ir: &'a Arena<'f>,
    locals: usize,
    /// Words in a set.
    words: usize,
    every: bool,
    /// For each label, the variables that are needed where a jump to it leads.
    at: Vec<Word>,
    /// For each label of a loop, those that are needed behind it.
    behind: Vec<Word>,
}

/// The loops that become functions, in a function whose wasm has `size` bytes. Most functions have none. With `every`, the sizes do
/// not matter.
pub fn find<'f>(ir: &Arena<'f>, body: List<'f>, size: usize, locals: usize, slots: usize, every: bool) -> Loops {
    let mut found = Loops::new();
    if size < FUNCTION && !every {
        return found;
    }
    let Some(last) = last_label(ir, body) else { return found };
    let words = (locals + slots * 4).div_ceil(64);
    let sets = vec![0; (last as usize + 1) * words];
    let mut search = Search { ir, locals, words, every, at: sets.clone(), behind: sets };
    let mut needed = vec![0; words];
    search.list(body, &mut needed);
    search.choose(body, &mut found);
    found
}

/// The largest label, or `None` if the statements nest too deeply.
fn last_label<'f>(ir: &Arena<'f>, body: List<'f>) -> Option<Label> {
    let (mut last, mut todo) = (0, vec![(body, 0)]);
    while let Some((list, level)) = todo.pop() {
        if level > MAX_LEVELS {
            return None;
        }
        for id in ir.items(list) {
            match ir.get(id) {
                Node::Block(label, body) | Node::Loop(label, body) => {
                    last = last.max(label);
                    todo.push((body, level + 1));
                }
                Node::If(_, yes, no) => todo.extend([(yes, level + 1), (no, level + 1)]),
                Node::Seq(list) | Node::BrTable(_, list) => todo.push((list, level + 1)),
                _ => {}
            }
        }
    }
    Some(last)
}

fn contains(set: &[Word], other: &[Word]) -> bool {
    set.iter().zip(other).all(|(a, b)| b & !a == 0)
}

fn add(set: &mut [Word], other: &[Word]) {
    set.iter_mut().zip(other).for_each(|(a, b)| *a |= b);
}

impl<'f> Search<'_, 'f> {
    fn set(&self, label: Label) -> std::ops::Range<usize> {
        label as usize * self.words..(label as usize + 1) * self.words
    }

    /// Calls `f` with every variable that a value reads.
    fn reads(&self, id: Id<'f>, f: &mut dyn FnMut(u32)) {
        match self.ir.get(id) {
            Node::Local(local) => f(local),
            Node::Slot(slot, ty) => f(self::slot(self.locals, slot, ty)),
            Node::Unary(_, a) | Node::Load(_, _, a) | Node::MemGrow(a) | Node::SetGlobal(_, a) | Node::Eval(a) => self.reads(a, f),
            Node::Binary(_, a, b) | Node::Store(_, _, a, b) => [a, b].into_iter().for_each(|id| self.reads(id, f)),
            Node::Select { cond: a, yes: b, no: c } | Node::MemCopy(a, b, c) | Node::MemFill(a, b, c) => [a, b, c].into_iter().for_each(|id| self.reads(id, f)),
            Node::Call(_, args) => self.ir.items(args).for_each(|id| self.reads(id, f)),
            Node::CallIndirect(_, index, args) => {
                self.reads(index, f);
                self.ir.items(args).for_each(|id| self.reads(id, f));
            }
            _ => {}
        }
    }

    fn need(&self, id: Id<'f>, needed: &mut [Word]) {
        self.reads(id, &mut |v| needed[v as usize / 64] |= 1 << (v % 64));
    }

    /// Goes backwards from the variables that are needed behind a list to those that are needed before it.
    fn list(&mut self, list: List<'f>, needed: &mut Vec<Word>) {
        for id in self.ir.items(list).rev() {
            self.statement(id, needed);
        }
    }

    fn statement(&mut self, id: Id<'f>, needed: &mut Vec<Word>) {
        match self.ir.get(id) {
            Node::SetLocal(local, value) => {
                needed[local as usize / 64] &= !(1 << (local % 64));
                self.need(value, needed);
            }
            Node::SetSlot(slot, ty, value) => {
                let v = self::slot(self.locals, slot, ty);
                needed[v as usize / 64] &= !(1 << (v % 64));
                self.need(value, needed);
            }
            Node::Seq(list) => self.list(list, needed),
            Node::Block(label, body) => {
                let set = self.set(label);
                self.at[set].copy_from_slice(needed);
                self.list(body, needed);
            }
            Node::Loop(label, body) => {
                let set = self.set(label);
                self.behind[set.clone()].copy_from_slice(needed);
                // The set only grows, also from one visit to the next, so each visit goes on from the last one.
                loop {
                    needed.copy_from_slice(&self.behind[set.clone()]);
                    self.list(body, needed);
                    if contains(&self.at[set.clone()], needed) {
                        break;
                    }
                    add(&mut self.at[set.clone()], needed);
                }
                needed.copy_from_slice(&self.at[set]);
            }
            Node::If(cond, yes, no) => {
                let mut other = needed.clone();
                self.list(no, &mut other);
                self.list(yes, needed);
                add(needed, &other);
                self.need(cond, needed);
            }
            Node::Br(label) => needed.copy_from_slice(&self.at[self.set(label)]),
            Node::BrIf(label, cond) => {
                add(needed, &self.at[self.set(label)]);
                self.need(cond, needed);
            }
            Node::BrTable(index, arms) => {
                let (behind, mut all) = (needed.clone(), vec![0; self.words]);
                for arm in self.ir.items(arms).filter(|&arm| !matches!(self.ir.get(arm), Node::I32(_))) {
                    needed.copy_from_slice(&behind);
                    self.statement(arm, needed);
                    add(&mut all, needed);
                }
                needed.copy_from_slice(&all);
                self.need(index, needed);
            }
            Node::Return(value) => {
                needed.fill(0);
                self.need(value, needed);
            }
            Node::ReturnVoid | Node::Trap => needed.fill(0),
            _ => self.need(id, needed),
        }
    }

    /// Takes the outermost loops that fit.
    fn choose(&self, list: List<'f>, found: &mut Loops) {
        for id in self.ir.items(list) {
            match self.ir.get(id) {
                Node::Loop(label, body) => match self.shares(label, body) {
                    Some(shares) => _ = found.insert(label, shares),
                    None => self.choose(body, found),
                },
                Node::Block(_, body) | Node::Seq(body) | Node::BrTable(_, body) => self.choose(body, found),
                Node::If(_, yes, no) => {
                    self.choose(yes, found);
                    self.choose(no, found);
                }
                _ => {}
            }
        }
    }

    /// What a loop shares with the rest, if it is one that becomes a function.
    fn shares(&self, label: Label, body: List<'f>) -> Option<Loop> {
        let (mut used, mut set) = (vec![0; self.words], vec![0; self.words]);
        // What is needed wherever the loop may lead to.
        let mut behind = self.behind[self.set(label)].to_vec();
        let mut found = Found::default();
        self.uses(label, body, &mut used, &mut set, &mut behind, &mut found);
        let all = |bits: &[Word]| -> Vec<u32> { (0..self.words as u32 * 64).filter(|v| bits[*v as usize / 64] >> (v % 64) & 1 == 1).collect() };
        let and = |a: &[Word], b: &[Word]| -> Vec<Word> { a.iter().zip(b).map(|(a, b)| a & b).collect() };
        add(&mut used, &set);
        let before = and(&self.at[self.set(label)], &used);
        let (reads, writes) = (all(&before), all(&and(&behind, &set)));
        let own = used.iter().zip(&before).map(|(a, b)| a & !b).collect::<Vec<_>>();
        let fits = (self.every || LOOP.contains(&found.statements)) && !found.returns && reads.len() <= READS && writes.len() <= WRITES;
        fits.then(|| Loop { reads, writes, own: all(&own) })
    }

    /// Collects the variables that a list uses and those that it sets, and what is needed where its jumps out of the loop lead.
    fn uses(&self, inside: Label, list: List<'f>, used: &mut [Word], set: &mut [Word], behind: &mut [Word], found: &mut Found) {
        for id in self.ir.items(list) {
            found.statements += 1;
            let mut leave = |label: Label| {
                // Labels increase with nesting.
                if label < inside {
                    add(behind, &self.at[self.set(label)]);
                }
            };
            match self.ir.get(id) {
                Node::SetLocal(local, value) => {
                    set[local as usize / 64] |= 1 << (local % 64);
                    self.need(value, used);
                }
                Node::SetSlot(slot, ty, value) => {
                    let v = self::slot(self.locals, slot, ty);
                    set[v as usize / 64] |= 1 << (v % 64);
                    self.need(value, used);
                }
                Node::Seq(body) | Node::Block(_, body) | Node::Loop(_, body) => self.uses(inside, body, used, set, behind, found),
                Node::If(cond, yes, no) => {
                    self.need(cond, used);
                    self.uses(inside, yes, used, set, behind, found);
                    self.uses(inside, no, used, set, behind, found);
                }
                Node::Br(label) => leave(label),
                Node::BrIf(label, cond) => {
                    leave(label);
                    self.need(cond, used);
                }
                Node::BrTable(index, arms) => {
                    self.need(index, used);
                    self.uses(inside, arms, used, set, behind, found);
                }
                Node::I32(_) => found.statements -= 1,
                Node::Return(_) | Node::ReturnVoid => found.returns = true,
                _ => self.need(id, used),
            }
        }
    }
}
