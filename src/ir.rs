//! Function-level IR: 16-byte nodes in a bump arena, addressed by 32-bit ids.
//!
//! The arena lives for exactly one function. [`Storage::scope`] brands every id with a lifetime that exists
//! only inside the closure, so an id that outlives its function is a compile error:
//!
//! ```compile_fail
//! let mut storage = wasm2blood::ir::Storage::default();
//! let leaked = storage.scope(|arena| arena.node(wasm2blood::ir::Node::MemSize));
//! ```

use std::marker::PhantomData;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Ty {
    I32,
    I64,
    F32,
    F64,
}

impl Ty {
    pub const ALL: [Ty; 4] = [Ty::I32, Ty::I64, Ty::F32, Ty::F64];

    pub fn name(self) -> &'static str {
        ["i32", "i64", "f32", "f64"][self as usize]
    }

    pub fn zero(self) -> &'static str {
        ["0i32", "0i64", "0.0f32", "0.0f64"][self as usize]
    }
}

/// Invariant in `'f`, so ids of different functions never unify.
type Brand<'f> = PhantomData<fn(&'f ()) -> &'f ()>;

#[derive(Clone, Copy)]
pub struct Id<'f>(u32, Brand<'f>);

/// A sequence of ids: an index into `lists`, where a length word precedes the items.
#[derive(Clone, Copy)]
pub struct List<'f>(u32, Brand<'f>);

/// Label of a `block`/`loop`/`if`, unique within a function and increasing with nesting.
pub type Label = u32;

/// The wasm opcode byte. `0xfc 0..=7` (saturating truncation) is mapped to `0xd0..=0xd7`.
pub type Op = u8;

#[derive(Clone, Copy)]
pub enum Node<'f> {
    // Values. 64-bit immediates are split so that a node stays 4-aligned and 16 bytes.
    I32(i32),
    I64([u32; 2]),
    F32(u32),
    F64([u32; 2]),
    Local(u32),
    Slot(u16, Ty),
    Global(u32),
    Unary(Op, Id<'f>),
    Binary(Op, Id<'f>, Id<'f>),
    Load(Op, u32, Id<'f>),
    Select {
        cond: Id<'f>,
        yes: Id<'f>,
        no: Id<'f>,
    },
    Call(u32, List<'f>),
    CallIndirect(u32, Id<'f>, List<'f>),
    MemSize,
    MemGrow(Id<'f>),

    // Statements.
    Store(Op, u32, Id<'f>, Id<'f>),
    SetLocal(u32, Id<'f>),
    SetSlot(u16, Ty, Id<'f>),
    SetGlobal(u32, Id<'f>),
    Eval(Id<'f>),
    MemCopy(Id<'f>, Id<'f>, Id<'f>),
    MemFill(Id<'f>, Id<'f>, Id<'f>),
    /// A region that `Br(label)` leaves.
    Block(Label, List<'f>),
    /// A region that `Br(label)` restarts.
    Loop(Label, List<'f>),
    If(Id<'f>, List<'f>, List<'f>),
    Seq(List<'f>),
    Br(Label),
    BrIf(Label, Id<'f>),
    /// Items are runs of `I32` case values, each run followed by its arm. The last arm is the default.
    BrTable(Id<'f>, List<'f>),
    Return(Id<'f>),
    ReturnVoid,
    Trap,
}

const _: () = assert!(size_of::<Node>() == 16);

/// A jump table on a byte covers all 256 values if it has at least this many cases. LLVM then drops the check for the
/// range of the table. Fewer cases are better off with comparisons.
pub const MIN_BYTE_CASES: usize = 64;

pub fn split(v: u64) -> [u32; 2] {
    [v as u32, (v >> 32) as u32]
}

pub fn join(v: [u32; 2]) -> u64 {
    v[0] as u64 | (v[1] as u64) << 32
}

pub struct Arena<'f> {
    nodes: Vec<Node<'f>>,
    lists: Vec<u32>,
}

impl<'f> Arena<'f> {
    #[inline]
    pub fn node(&mut self, node: Node<'f>) -> Id<'f> {
        let id = self.nodes.len() as u32;
        self.nodes.push(node);
        Id(id, PhantomData)
    }

    #[inline]
    pub fn get(&self, id: Id<'f>) -> Node<'f> {
        self.nodes[id.0 as usize]
    }

    /// A value whose low byte is `id`, if `id` is never above 255.
    pub fn byte(&self, id: Id<'f>) -> Option<Id<'f>> {
        match self.get(id) {
            Node::Load(0x2d | 0x31, ..) => Some(id),
            Node::Unary(0xa7 | 0xad, value) => self.byte(value),
            Node::Binary(0x71 | 0x83, value, mask) => match self.get(mask) {
                Node::I32(255) | Node::I64([255, 0]) => Some(value),
                Node::I32(0..255) | Node::I64([0..255, 0]) => Some(id),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn list(&mut self, items: impl ExactSizeIterator<Item = Id<'f>>) -> List<'f> {
        let at = self.lists.len() as u32;
        self.lists.push(items.len() as u32);
        self.lists.extend(items.map(|id| id.0));
        List(at, PhantomData)
    }

    pub fn empty(&mut self) -> List<'f> {
        self.list(std::iter::empty())
    }

    #[inline]
    pub fn items(&self, list: List<'f>) -> impl ExactSizeIterator<Item = Id<'f>> + DoubleEndedIterator + '_ {
        let at = list.0 as usize;
        let len = self.lists[at] as usize;
        self.lists[at + 1..at + 1 + len].iter().map(|&id| Id(id, PhantomData))
    }

    pub fn last(&self, list: List<'f>) -> Option<Node<'f>> {
        self.items(list).next_back().map(|id| self.get(id))
    }

    /// Drops the last item in place. Every list has a single owner, so nothing else observes this.
    pub fn pop_last(&mut self, list: List<'f>) {
        self.lists[list.0 as usize] -= 1;
    }

    /// Integer comparisons are flipped instead of wrapped, `!!x` collapses.
    pub fn negate(&mut self, cond: Id<'f>) -> Id<'f> {
        let node = match self.get(cond) {
            Node::Unary(0x45, inner) => return inner,
            Node::Binary(op @ 0x46..=0x4f, a, b) => Node::Binary(0x46 + INVERSE[(op - 0x46) as usize], a, b),
            Node::Binary(op @ 0x51..=0x5a, a, b) => Node::Binary(0x51 + INVERSE[(op - 0x51) as usize], a, b),
            _ => Node::Unary(0x45, cond),
        };
        self.node(node)
    }
}

/// eq ne lt_s lt_u gt_s gt_u le_s le_u ge_s ge_u -> the index of the opposite comparison.
const INVERSE: [u8; 10] = [1, 0, 8, 9, 6, 7, 4, 5, 2, 3];

/// Owns the arena's memory between functions.
#[derive(Default)]
pub struct Storage {
    nodes: Vec<Node<'static>>,
    lists: Vec<u32>,
}

impl Storage {
    /// Runs `f` with an empty arena and reclaims its memory afterwards.
    pub fn scope<R>(&mut self, f: impl for<'f> FnOnce(&mut Arena<'f>) -> R) -> R {
        let mut arena = Arena { nodes: recycle(std::mem::take(&mut self.nodes)), lists: std::mem::take(&mut self.lists) };
        arena.lists.clear();
        let result = f(&mut arena);
        self.nodes = recycle(arena.nodes);
        self.lists = arena.lists;
        result
    }
}

/// Empties a vector and changes the lifetime of its elements. Collecting in place keeps the allocation.
pub fn recycle<A, B>(mut items: Vec<A>) -> Vec<B> {
    const { assert!(size_of::<A>() == size_of::<B>() && align_of::<A>() == align_of::<B>()) };
    items.clear();
    items.into_iter().map(|_| unreachable!()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scopes_reuse_the_same_memory() {
        let mut storage = Storage::default();
        storage.scope(|arena| (0..1000).for_each(|i| _ = arena.node(Node::I32(i))));
        let (at, capacity) = (storage.nodes.as_ptr() as usize, storage.nodes.capacity());
        assert!(capacity >= 1000);
        storage.scope(|arena| {
            let id = arena.node(Node::I32(7));
            assert!(matches!(arena.get(id), Node::I32(7)));
        });
        assert_eq!((at, capacity), (storage.nodes.as_ptr() as usize, storage.nodes.capacity()));
    }

    #[test]
    fn lists_keep_order_and_drop_the_last_item() {
        Storage::default().scope(|arena| {
            let ids: Vec<_> = (0..3).map(|i| arena.node(Node::I32(i))).collect();
            let list = arena.list(ids.into_iter());
            arena.pop_last(list);
            let values: Vec<_> = arena.items(list).map(|id| arena.get(id)).collect();
            assert!(matches!(values[..], [Node::I32(0), Node::I32(1)]));
        });
    }
}
