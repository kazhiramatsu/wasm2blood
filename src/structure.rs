//! Rebuilds the nesting of a function from its control flow, for functions that nest too deeply for Blood.
//!
//! In wasm, every case of a `switch` ends a block of its own, so hundreds of cases nest hundreds of blocks deep. Here
//! the statements first become a graph of basic blocks. A block that is reached in one way only then goes right where
//! the jump to it was, for example into an arm of a `match`. What is left are the blocks where several ways meet: each
//! goes behind a region that the jumps leave, inside the block that dominates it. This is the method of Norman Ramsey,
//! "Beyond Relooper" (2022).
//!
//! Nothing here is recursive: wasm may nest as deeply as it likes.

use crate::ir::{Arena, Id, Label, List, Node};

/// Values of a `match` arm beyond which it is written several times, so nothing large may go into it.
const MAX_CASES: usize = 512;
/// Limits the search for dominators, which takes quadratic time for some graphs.
const STEPS_PER_BLOCK: usize = 64;

/// No block, or the end of the function.
const NONE: u32 = u32::MAX;

#[derive(Clone, Copy)]
enum End<'f> {
    /// Leaves the function by its last statement.
    Stop,
    Jump(u32),
    Branch(Id<'f>, u32, u32),
    /// A `br_table` with its arms, and where the targets of the arms begin in `targets`.
    Table(Id<'f>, List<'f>, u32),
}

#[derive(Clone, Copy)]
struct Block<'f> {
    /// Range of `statements`.
    first: u32,
    last: u32,
    end: End<'f>,
    /// The first block of the innermost loop around this one, or `NONE`.
    inside: u32,
}

struct Graph<'f> {
    blocks: Vec<Block<'f>>,
    statements: Vec<Id<'f>>,
    /// Blocks that the arms of tables lead to.
    targets: Vec<u32>,
    /// The block being filled, or `NONE` after a jump.
    current: u32,
    /// The first block of the loop being read, or `NONE`.
    inside: u32,
    /// For the first block of a loop, that of the loop around it.
    around: Vec<u32>,
}

/// What is left to do while reading, the next thing last.
enum Read<'f> {
    Items(List<'f>, usize),
    /// Continue in this block. The code before it leads there too, if its end can be reached.
    Enter(u32),
    /// The same, but the code before it leads to the second block.
    Other(u32, u32),
    /// One arm of a table, which leaves by a jump.
    Arm(u32, Id<'f>),
    /// The end of the loop that is inside this one.
    Leave(u32),
}

impl<'f> Graph<'f> {
    fn new_block(&mut self) -> u32 {
        self.blocks.push(Block { first: 0, last: 0, end: End::Stop, inside: self.inside });
        self.blocks.len() as u32 - 1
    }

    fn start(&mut self, block: u32) {
        self.blocks[block as usize].first = self.statements.len() as u32;
        self.current = block;
    }

    fn finish(&mut self, end: End<'f>) {
        if self.current != NONE {
            let block = &mut self.blocks[self.current as usize];
            (block.last, block.end) = (self.statements.len() as u32, end);
            self.current = NONE;
        }
    }

    fn read(ir: &mut Arena<'f>, body: List<'f>) -> Self {
        let mut graph = Graph { blocks: vec![], statements: vec![], targets: vec![], current: NONE, inside: NONE, around: vec![] };
        // Where a jump to each label leads.
        let mut labels: Vec<u32> = vec![];
        let set = |labels: &mut Vec<u32>, label: Label, block: u32| {
            labels.resize(labels.len().max(label as usize + 1), NONE);
            labels[label as usize] = block;
        };
        let entry = graph.new_block();
        graph.start(entry);
        let mut tasks = vec![Read::Items(body, 0)];
        while let Some(task) = tasks.pop() {
            let id = match task {
                Read::Items(list, index) => {
                    let Some(id) = ir.items(list).nth(index) else { continue };
                    tasks.push(Read::Items(list, index + 1));
                    id
                }
                Read::Enter(block) => {
                    graph.finish(End::Jump(block));
                    graph.start(block);
                    continue;
                }
                Read::Other(block, after) => {
                    graph.finish(End::Jump(after));
                    graph.start(block);
                    continue;
                }
                Read::Arm(block, id) => {
                    graph.start(block);
                    id
                }
                Read::Leave(outer) => {
                    graph.inside = outer;
                    continue;
                }
            };
            match ir.get(id) {
                Node::Seq(list) => tasks.push(Read::Items(list, 0)),
                Node::Block(label, body) => {
                    let after = graph.new_block();
                    set(&mut labels, label, after);
                    tasks.push(Read::Enter(after));
                    tasks.push(Read::Items(body, 0));
                }
                Node::Loop(label, body) => {
                    let head = graph.new_block();
                    set(&mut labels, label, head);
                    graph.finish(End::Jump(head));
                    graph.start(head);
                    tasks.push(Read::Leave(graph.inside));
                    graph.around.resize(head as usize + 1, NONE);
                    graph.around[head as usize] = graph.inside;
                    graph.inside = head;
                    graph.blocks[head as usize].inside = head;
                    tasks.push(Read::Items(body, 0));
                }
                Node::If(cond, yes, no) => {
                    let (then, after) = (graph.new_block(), graph.new_block());
                    let other = if ir.items(no).len() > 0 { graph.new_block() } else { after };
                    graph.finish(End::Branch(cond, then, other));
                    graph.start(then);
                    tasks.push(Read::Enter(after));
                    if other != after {
                        tasks.push(Read::Items(no, 0));
                        tasks.push(Read::Other(other, after));
                    }
                    tasks.push(Read::Items(yes, 0));
                }
                Node::Br(label) => graph.finish(End::Jump(labels[label as usize])),
                Node::BrIf(label, cond) => {
                    let next = graph.new_block();
                    graph.finish(End::Branch(cond, labels[label as usize], next));
                    graph.start(next);
                }
                Node::BrTable(index, arms) => {
                    let first = graph.targets.len() as u32;
                    for arm in ir.items(arms) {
                        match ir.get(arm) {
                            Node::I32(_) => {}
                            Node::Br(label) => graph.targets.push(labels[label as usize]),
                            _ => {
                                let block = graph.new_block();
                                graph.targets.push(block);
                                tasks.push(Read::Arm(block, arm));
                            }
                        }
                    }
                    graph.finish(End::Table(index, arms, first));
                }
                Node::Return(_) | Node::ReturnVoid | Node::Trap => {
                    graph.statements.push(id);
                    graph.finish(End::Stop);
                }
                _ => graph.statements.push(id),
            }
        }
        // Only a function without a result reaches its end.
        if graph.current != NONE {
            let end = ir.node(Node::ReturnVoid);
            graph.statements.push(end);
            graph.finish(End::Stop);
        }
        graph.skip_empty_blocks();
        graph
    }

    /// Lets jumps to a block without statements lead to where that block jumps. The first block of a loop stays, as all
    /// others in the loop refer to it.
    fn skip_empty_blocks(&mut self) {
        let blocks = &self.blocks;
        // Every block looks for itself, so this has to stop at some point.
        let end = |mut block: u32| {
            for _ in 0..100 {
                match blocks[block as usize] {
                    Block { first, last, end: End::Jump(next), inside } if first == last && inside != block => block = next,
                    _ => break,
                }
            }
            block
        };
        self.targets.iter_mut().for_each(|t| *t = end(*t));
        let ends: Vec<End> = blocks
            .iter()
            .map(|b| match b.end {
                End::Jump(to) => End::Jump(end(to)),
                End::Branch(cond, yes, no) => End::Branch(cond, end(yes), end(no)),
                end => end,
            })
            .collect();
        self.blocks.iter_mut().zip(ends).for_each(|(b, end)| b.end = end);
    }

    /// The first block of the loop around the loop that starts with `head`.
    fn parent(&self, head: u32) -> u32 {
        self.around[head as usize]
    }

    /// Calls `f` with every block that `block` may continue with, and how often the jump to it will be written.
    fn successors(&self, ir: &Arena<'f>, block: u32, mut f: impl FnMut(u32, u32)) {
        match self.blocks[block as usize].end {
            End::Stop => {}
            End::Jump(to) => f(to, 1),
            End::Branch(_, yes, no) => {
                f(yes, 1);
                f(no, 1);
            }
            End::Table(_, arms, first) => {
                let (mut arm, mut cases) = (first as usize, 0);
                for id in ir.items(arms) {
                    if matches!(ir.get(id), Node::I32(_)) {
                        cases += 1;
                        continue;
                    }
                    f(self.targets[arm], if cases > MAX_CASES { 2 } else { 1 });
                    (arm, cases) = (arm + 1, 0);
                }
            }
        }
    }
}

/// The order of the blocks and what it says about them. Blocks are known by their place in the order from here on.
struct Order {
    /// Blocks in reverse postorder: every block comes after those that lead to it, except for jumps back.
    blocks: Vec<u32>,
    place: Vec<u32>,
    is_loop: Vec<bool>,
    /// The block does not go where the jump to it is, because there are several such jumps, or because it belongs
    /// outside of the loop that the jump is in.
    is_apart: Vec<bool>,
    /// Those blocks for each block that they come after, the last one first: `apart[b]` starts a list through `next`.
    apart: Vec<u32>,
    /// The same for blocks that come after the whole loop that starts with the block.
    after_loop: Vec<u32>,
    next: Vec<u32>,
}

impl Order {
    /// `None` if this would take too long.
    fn new<'f>(graph: &Graph<'f>, ir: &Arena<'f>) -> Option<Self> {
        let count = graph.blocks.len();
        let (mut place, mut order) = (vec![NONE; count], vec![]);
        // Blocks to visit, and blocks whose successors have all been visited (marked by the flag).
        let mut stack = vec![(0, false)];
        let mut seen = vec![false; count];
        while let Some((block, done)) = stack.pop() {
            if done {
                order.push(block);
            } else if !std::mem::replace(&mut seen[block as usize], true) {
                stack.push((block, true));
                // The last one pushed is visited first and ends up last, so the order is close to that of the code.
                graph.successors(ir, block, |to, _| {
                    if !seen[to as usize] {
                        stack.push((to, false));
                    }
                });
            }
        }
        order.reverse();
        order.iter().enumerate().for_each(|(i, &b)| place[b as usize] = i as u32);

        let count = order.len();
        let mut ways = vec![0; count];
        let mut is_loop = vec![false; count];
        // The jumps to each block, except those back: `from[b]` starts a list through `also`.
        let (mut from, mut also) = (vec![NONE; count], vec![]);
        for (i, &block) in order.iter().enumerate() {
            graph.successors(ir, block, |to, times| {
                let to = place[to as usize] as usize;
                if to <= i {
                    is_loop[to] = true;
                } else {
                    ways[to] += times;
                    also.push((i as u32, from[to]));
                    from[to] = also.len() as u32 - 1;
                }
            });
        }

        // Without jumps back, which cannot matter as wasm only jumps back to blocks that dominate the jump, one pass
        // is enough.
        let mut dominator = vec![0u32; count];
        let mut steps = 0;
        for block in 1..count {
            let mut edge = from[block];
            let mut common = also[edge as usize].0;
            edge = also[edge as usize].1;
            while edge != NONE {
                let (mut other, next) = also[edge as usize];
                while common != other {
                    let later = if common > other { &mut common } else { &mut other };
                    *later = dominator[*later as usize];
                    steps += 1;
                }
                if steps > STEPS_PER_BLOCK * count {
                    return None;
                }
                edge = next;
            }
            dominator[block] = common;
        }

        // The loop around a block, or around a loop.
        let outer = |block: usize, own: bool| {
            let mut head = graph.blocks[order[block] as usize].inside;
            loop {
                if head == NONE {
                    return NONE;
                }
                let at = place[head as usize];
                // Something that nothing jumps back to is no loop.
                if is_loop[at as usize] && (own || at as usize != block) {
                    return at;
                }
                head = graph.parent(head);
            }
        };
        let mut is_apart = vec![false; count];
        let (mut apart, mut after_loop, mut next) = (vec![NONE; count], vec![NONE; count], vec![NONE; count]);
        // How many loops are around each block, itself included.
        let mut depth = vec![0u32; count];
        for block in 0..count {
            let around = outer(block, false);
            depth[block] = if around == NONE { 0 } else { depth[around as usize] } + u32::from(is_loop[block]);
        }
        for block in 1..count {
            // The outermost loop that the dominator is in, but not this block. A loop counts as what is around it here.
            let around = depth[block] - u32::from(is_loop[block]);
            let mut head = outer(dominator[block] as usize, true);
            let mut left = NONE;
            while head != NONE && depth[head as usize] > around {
                left = head;
                head = outer(head as usize, false);
                steps += 1;
            }
            if steps > STEPS_PER_BLOCK * count {
                return None;
            }
            let list = if left != NONE {
                &mut after_loop[left as usize]
            } else if ways[block] > 1 {
                &mut apart[dominator[block] as usize]
            } else {
                continue;
            };
            is_apart[block] = true;
            next[block] = std::mem::replace(list, block as u32);
        }
        Some(Order { blocks: order, place, is_loop, is_apart, apart, after_loop, next })
    }
}

/// A list that is finished, and whether its end cannot be reached.
#[derive(Clone, Copy)]
struct Done<'f> {
    list: List<'f>,
    leaves: bool,
}

/// What is left to do while writing, the next thing last. `follow` is the block that comes next when the code just
/// ends, so that no jump there is needed.
enum Write<'f> {
    /// A block with everything that it dominates.
    Tree {
        block: u32,
        follow: u32,
    },
    /// The statements of a block and its end.
    Body {
        block: u32,
        follow: u32,
    },
    /// Continue with a block from another one.
    Go {
        from: u32,
        to: u32,
        follow: u32,
    },
    /// Turn the statements from `start` on into a region.
    Region {
        label: Label,
        is_loop: bool,
        start: usize,
    },
    Then {
        cond: Id<'f>,
        start: usize,
        from: u32,
        other: u32,
        follow: u32,
    },
    Else {
        cond: Id<'f>,
        start: usize,
        yes: Done<'f>,
    },
    /// The arms of a table that are done are in `arms` from the third number on.
    Arm {
        block: u32,
        item: usize,
        arm: usize,
        first: usize,
        start: usize,
        leaves: bool,
        follow: u32,
    },
}

struct Writer<'a, 'f> {
    ir: &'a mut Arena<'f>,
    graph: Graph<'f>,
    order: Order,
    /// Statements of unfinished lists, each with whether the code after it cannot be reached.
    statements: Vec<(Id<'f>, bool)>,
    arms: Vec<Id<'f>>,
    tasks: Vec<Write<'f>>,
    /// Labels of the regions that jumps leave, or continue, to get to a block.
    exits: Vec<Label>,
    heads: Vec<Label>,
    /// Whether there is a jump to each label.
    used: Vec<bool>,
}

/// The same function with less nesting, or `None` if that would take too long.
pub fn restructure<'f>(ir: &mut Arena<'f>, body: List<'f>) -> Option<List<'f>> {
    let graph = Graph::read(ir, body);
    let order = Order::new(&graph, ir)?;
    let count = order.blocks.len();
    let tasks = vec![Write::Tree { block: 0, follow: NONE }];
    // Label 0 means "none" to the emitter.
    let mut w = Writer { ir, graph, order, statements: vec![], arms: vec![], tasks, exits: vec![0; count], heads: vec![0; count], used: vec![false] };
    while let Some(task) = w.tasks.pop() {
        w.run(task);
    }
    Some(w.take(0).list)
}

impl<'f> Writer<'_, 'f> {
    fn run(&mut self, task: Write<'f>) {
        match task {
            Write::Tree { block, follow } => {
                let start = self.statements.len();
                let follow = self.regions(self.order.after_loop[block as usize], follow, start);
                if self.order.is_loop[block as usize] {
                    let label = self.new_label();
                    self.heads[block as usize] = label;
                    self.tasks.push(Write::Region { label, is_loop: true, start });
                }
                let follow = self.regions(self.order.apart[block as usize], follow, start);
                self.tasks.push(Write::Body { block, follow });
            }
            Write::Body { block, follow } => self.body(block, follow),
            Write::Go { from, to, follow } => match self.jump(from, to, follow) {
                Some(Some(label)) => {
                    self.use_label(label);
                    self.push(Node::Br(label), true);
                }
                Some(None) => {}
                None => self.tasks.push(Write::Tree { block: to, follow }),
            },
            // Without a jump, the code just goes on.
            Write::Region { label, .. } if !self.used[label as usize] => {}
            Write::Region { label, is_loop, start } => {
                let Done { list, leaves } = self.take(start);
                if is_loop { self.push(Node::Loop(label, list), leaves) } else { self.push(Node::Block(label, list), false) }
            }
            Write::Then { cond, start, from, other, follow } => {
                let yes = self.take(start);
                if yes.leaves {
                    // What comes next needs no `else`, and so no nesting.
                    let nothing = self.ir.empty();
                    self.push(Node::If(cond, yes.list, nothing), false);
                } else {
                    self.tasks.push(Write::Else { cond, start: self.statements.len(), yes });
                }
                self.tasks.push(Write::Go { from, to: other, follow });
            }
            Write::Else { cond, start, yes } => {
                let no = self.take(start);
                self.push(Node::If(cond, yes.list, no.list), false);
            }
            Write::Arm { block, item, arm, first, start, leaves, follow } => self.arm((block, item, arm), first, start, leaves, follow),
        }
    }

    /// Puts what starts at `start` into a region for each block of a list, with the block behind it. The last block
    /// gets the outermost region. Returns the first one, which follows directly.
    fn regions(&mut self, mut block: u32, mut follow: u32, start: usize) -> u32 {
        while block != NONE {
            let label = self.new_label();
            self.exits[block as usize] = label;
            self.tasks.push(Write::Tree { block, follow });
            self.tasks.push(Write::Region { label, is_loop: false, start });
            follow = block;
            block = self.order.next[block as usize];
        }
        follow
    }

    /// Labels increase with nesting.
    fn new_label(&mut self) -> Label {
        self.used.push(false);
        self.used.len() as Label - 1
    }

    fn use_label(&mut self, label: Label) -> Label {
        self.used[label as usize] = true;
        label
    }

    fn push(&mut self, node: Node<'f>, leaves: bool) {
        self.statements.push((self.ir.node(node), leaves));
    }

    /// Takes the statements from `start` on.
    fn take(&mut self, start: usize) -> Done<'f> {
        let leaves = self.statements[start..].last().is_some_and(|s| s.1);
        let list = self.ir.list(self.statements[start..].iter().map(|s| s.0));
        self.statements.truncate(start);
        Done { list, leaves }
    }

    /// How to get from one block to another: by a jump to a label, by doing nothing, or (`None`) by writing it here.
    fn jump(&self, from: u32, to: u32, follow: u32) -> Option<Option<Label>> {
        if to <= from {
            Some(Some(self.heads[to as usize]))
        } else if to == follow {
            Some(None)
        } else if self.order.is_apart[to as usize] {
            Some(Some(self.exits[to as usize]))
        } else {
            None
        }
    }

    fn body(&mut self, block: u32, follow: u32) {
        let Block { first, last, end, .. } = self.graph.blocks[self.order.blocks[block as usize] as usize];
        for i in first as usize..last as usize {
            let id = self.graph.statements[i];
            let leaves = matches!(self.ir.get(id), Node::Return(_) | Node::ReturnVoid | Node::Trap);
            self.statements.push((id, leaves));
        }
        let place = |b: u32| self.order.place[b as usize];
        match end {
            End::Stop => {}
            End::Jump(to) => {
                let to = place(to);
                self.tasks.push(Write::Go { from: block, to, follow });
            }
            End::Branch(cond, yes, no) => {
                let (yes, no) = (place(yes), place(no));
                match (self.jump(block, yes, follow), self.jump(block, no, follow)) {
                    // Nothing to do on one side.
                    (Some(None), Some(None)) => {
                        let (yes, no) = (self.ir.empty(), self.ir.empty());
                        self.push(Node::If(cond, yes, no), false);
                    }
                    (Some(None), _) => self.branch(cond, true, block, no, yes, follow),
                    // A plain jump goes first, so that the other side need not nest.
                    (Some(Some(label)), _) => self.jump_if(cond, label, block, no, follow),
                    (_, Some(Some(label))) => {
                        let cond = self.ir.negate(cond);
                        self.jump_if(cond, label, block, yes, follow);
                    }
                    _ => self.branch(cond, false, block, yes, no, follow),
                }
            }
            End::Table(..) => {
                let (first, start) = (self.arms.len(), self.statements.len());
                self.arm((block, 0, 0), first, start, true, follow);
            }
        }
    }

    /// `if cond { yes } else { no }`, or with the condition negated.
    fn branch(&mut self, cond: Id<'f>, negate: bool, from: u32, yes: u32, no: u32, follow: u32) {
        let cond = if negate { self.ir.negate(cond) } else { cond };
        self.tasks.push(Write::Then { cond, start: self.statements.len(), from, other: no, follow });
        self.tasks.push(Write::Go { from, to: yes, follow });
    }

    fn jump_if(&mut self, cond: Id<'f>, label: Label, from: u32, other: u32, follow: u32) {
        self.use_label(label);
        self.push(Node::BrIf(label, cond), false);
        self.tasks.push(Write::Go { from, to: other, follow });
    }

    /// Finishes one arm of a table and starts the next. `item` counts the arms and their values, `arm` the arms.
    fn arm(&mut self, (block, mut item, arm): (u32, usize, usize), first: usize, start: usize, leaves: bool, follow: u32) {
        let End::Table(index, arms, targets) = self.graph.blocks[self.order.blocks[block as usize] as usize].end else { unreachable!() };
        let mut leaves = leaves;
        if arm > 0 {
            let done = self.take(start);
            leaves &= done.leaves;
            let single = if self.ir.items(done.list).len() == 1 { self.ir.items(done.list).next() } else { None };
            let id = single.unwrap_or_else(|| self.ir.node(Node::Seq(done.list)));
            self.arms.push(id);
        }
        while let Some(id) = self.ir.items(arms).nth(item) {
            item += 1;
            if matches!(self.ir.get(id), Node::I32(_)) {
                self.arms.push(id);
                continue;
            }
            let to = self.order.place[self.graph.targets[targets as usize + arm] as usize];
            self.tasks.push(Write::Arm { block, item, arm: arm + 1, first, start, leaves, follow });
            self.tasks.push(Write::Go { from: block, to, follow });
            return;
        }
        let list = self.ir.list(self.arms[first..].iter().copied());
        self.arms.truncate(first);
        self.push(Node::BrTable(index, list), leaves);
    }
}
