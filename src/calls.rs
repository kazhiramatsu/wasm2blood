//! Which functions call which: finds dead functions and decides whether `malloc` can be replaced.

use crate::module::Module;
use std::ops::Range;

#[derive(Default, Clone)]
pub struct Calls {
    /// Where the direct callees of each function are in `callees`. Empty for imports.
    direct: Vec<Range<u32>>,
    callees: Vec<u32>,
    /// The same for the canonical types used by `call_indirect`.
    indirect: Vec<Range<u32>>,
    types: Vec<u32>,
}

fn sort_from(list: &mut Vec<u32>, start: usize) -> Range<u32> {
    list[start..].sort_unstable();
    let mut end = start;
    for i in start..list.len() {
        if end == start || list[i] != list[end - 1] {
            list[end] = list[i];
            end += 1;
        }
    }
    list.truncate(end);
    start as u32..end as u32
}

impl Calls {
    pub fn collect(module: &Module) -> Self {
        let count = module.funcs.len();
        let mut calls = Calls { direct: vec![0..0; count], callees: Vec::with_capacity(count * 4), indirect: vec![0..0; count], types: vec![] };
        for func in module.imported()..module.funcs.len() as u32 {
            let (direct, indirect) = (calls.callees.len(), calls.types.len());
            // Lowering reports what cannot be read; the calls seen up to that point are enough here.
            let _ = scan(module, func, &mut calls.callees, &mut calls.types);
            calls.direct[func as usize] = sort_from(&mut calls.callees, direct);
            calls.indirect[func as usize] = sort_from(&mut calls.types, indirect);
        }
        calls
    }

    pub fn callees(&self, func: u32) -> &[u32] {
        let range = &self.direct[func as usize];
        &self.callees[range.start as usize..range.end as usize]
    }

    /// Forgets what a function calls directly.
    pub fn cut(&mut self, func: u32) {
        self.direct[func as usize] = 0..0;
    }

    pub fn reachable(&self, roots: impl IntoIterator<Item = u32>) -> Vec<bool> {
        let mut seen = vec![false; self.direct.len()];
        let mut queue: Vec<u32> = roots.into_iter().collect();
        while let Some(func) = queue.pop() {
            if !std::mem::replace(&mut seen[func as usize], true) {
                queue.extend(self.callees(func));
            }
        }
        seen
    }
}

impl Calls {
    /// Functions that can run, and the types `call_indirect` is used with. A table entry only counts once a
    /// live function calls through the table with its type.
    pub fn live(&self, module: &Module) -> (Vec<bool>, Vec<u32>) {
        let mut seen = vec![false; self.direct.len()];
        let mut types = vec![];
        let mut queue: Vec<u32> = module.exports.iter().map(|e| e.1).chain(module.start).collect();
        while let Some(func) = queue.pop() {
            if std::mem::replace(&mut seen[func as usize], true) {
                continue;
            }
            queue.extend(self.callees(func));
            let indirect = &self.indirect[func as usize];
            for &ty in &self.types[indirect.start as usize..indirect.end as usize] {
                if !types.contains(&ty) {
                    types.push(ty);
                    queue.extend(module.table.iter().map(|e| e.1).filter(|&f| module.funcs[f as usize] == ty));
                }
            }
        }
        types.sort_unstable();
        (seen, types)
    }
}

fn scan(module: &Module, func: u32, callees: &mut Vec<u32>, indirect: &mut Vec<u32>) -> Result<(), &'static str> {
    let mut r = module.body(func).unwrap();
    for _ in 0..r.u32()? {
        r.u32()?;
        r.value_type()?;
    }
    let mut depth = 0;
    loop {
        match r.byte()? {
            0x10 => {
                // Bodies are validated later, on the worker threads.
                let func = r.u32()?;
                if func as usize >= module.funcs.len() {
                    return Err("malformed function body");
                }
                callees.push(func);
            }
            0x11 => {
                let ty = r.u32()?;
                r.u32()?;
                indirect.extend(module.canonical.get(ty as usize));
            }
            0x0b if depth == 0 => return Ok(()),
            0x0b => depth -= 1,
            op => {
                depth += matches!(op, 0x02..=0x04) as u32;
                r.skip_immediates(op)?;
            }
        }
    }
}

/// Everything that may be called from outside the call graph: exports, start and any function in a table.
pub fn roots(module: &Module) -> Vec<u32> {
    let exports = module.exports.iter().map(|e| e.1);
    exports.chain(module.start).chain(module.referenced.iter().copied()).collect()
}
