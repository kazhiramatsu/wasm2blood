//! Which functions call which: finds dead functions and decides whether `malloc` can be replaced.

use crate::module::Module;

#[derive(Default, Clone)]
pub struct Calls {
    /// Direct callees of each function. Empty for imports.
    pub callees: Vec<Vec<u32>>,
    /// Canonical types used by `call_indirect`, per function.
    pub indirect: Vec<Vec<u32>>,
}

impl Calls {
    pub fn collect(module: &Module) -> Self {
        let mut calls = Calls { callees: vec![vec![]; module.funcs.len()], indirect: vec![vec![]; module.funcs.len()] };
        for func in module.imported()..module.funcs.len() as u32 {
            let (callees, indirect) = (&mut calls.callees[func as usize], &mut calls.indirect[func as usize]);
            // Lowering reports what cannot be read; the calls seen up to that point are enough here.
            let _ = scan(module, func, callees, indirect);
            callees.sort_unstable();
            callees.dedup();
        }
        calls
    }

    pub fn reachable(&self, roots: impl IntoIterator<Item = u32>) -> Vec<bool> {
        let mut seen = vec![false; self.callees.len()];
        let mut queue: Vec<u32> = roots.into_iter().collect();
        while let Some(func) = queue.pop() {
            if !std::mem::replace(&mut seen[func as usize], true) {
                queue.extend(&self.callees[func as usize]);
            }
        }
        seen
    }
}

impl Calls {
    /// Functions that can run, and the types `call_indirect` is used with. A table entry only counts once a
    /// live function calls through the table with its type.
    pub fn live(&self, module: &Module) -> (Vec<bool>, Vec<u32>) {
        let mut seen = vec![false; self.callees.len()];
        let mut types = vec![];
        let mut queue: Vec<u32> = module.exports.iter().map(|e| e.1).chain(module.start).collect();
        while let Some(func) = queue.pop() {
            if std::mem::replace(&mut seen[func as usize], true) {
                continue;
            }
            queue.extend(&self.callees[func as usize]);
            for &ty in &self.indirect[func as usize] {
                if !types.contains(&ty) {
                    types.push(ty);
                    queue.extend(module.table.values().filter(|&&f| module.funcs[f as usize] == ty));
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
