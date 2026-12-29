//! WASI preview 1: the output implements what modules ask for most on top of a service, `Wasi`, that the caller provides.

use crate::{
    calls::Calls,
    ir::Ty,
    module::{FuncType, Module},
};

pub const RUNTIME: &str = include_str!("../runtime/wasi.blood");

/// The functions in the runtime with their parameters: `i` for `i32` and `I` for `i64`.
const KNOWN: [(&str, &str); 15] = [
    ("args_get", "ii"),
    ("args_sizes_get", "ii"),
    ("clock_res_get", "ii"),
    ("clock_time_get", "iIi"),
    ("environ_get", "ii"),
    ("environ_sizes_get", "ii"),
    ("fd_close", "i"),
    ("fd_fdstat_get", "ii"),
    ("fd_read", "iiii"),
    ("fd_seek", "iIii"),
    ("fd_write", "iiii"),
    ("poll_oneoff", "iiii"),
    ("proc_exit", "i"),
    ("random_get", "ii"),
    ("sched_yield", ""),
];

/// Those of them that need nothing from the caller.
const PURE: [&str; 4] = ["clock_res_get", "fd_close", "fd_seek", "sched_yield"];

#[derive(Clone, Copy, PartialEq)]
pub enum Call {
    /// The runtime has it, under this name.
    Known(&'static str),
    /// It always fails with this number.
    Fails(i32),
}

/// What an import is to WASI, if anything. One with another type than WASI gives it is left to the host.
pub fn call(module: &Module, import: usize) -> Option<Call> {
    let i = &module.imports[import];
    if i.module != "wasi_snapshot_preview1" {
        return None;
    }
    let ty = module.func_type(import as u32);
    let FuncType { params, result, unsupported: false } = ty else { return None };
    if let Some((name, expected)) = KNOWN.iter().find(|known| known.0 == i.name) {
        let same = params.len() == expected.len() && params.iter().zip(expected.bytes()).all(|(&p, e)| p == if e == b'i' { Ty::I32 } else { Ty::I64 });
        return (same && *result == (*name != "proc_exit").then_some(Ty::I32)).then_some(Call::Known(name));
    }
    // "No such descriptor", which ends the search for open directories, or "not supported".
    let of_a_file = ["fd_", "path_", "sock_"].iter().any(|start| i.name.starts_with(start));
    (*result == Some(Ty::I32)).then_some(Call::Fails(if of_a_file { 8 } else { 52 }))
}

/// Which functions, and which types of indirect calls, need the service, as something that they call does.
#[derive(Default)]
pub struct Asks {
    funcs: Vec<bool>,
    types: Vec<bool>,
}

impl Asks {
    pub fn find(module: &Module, calls: &Calls, live: &[bool]) -> Self {
        let asks = |i: usize| matches!(call(module, i), Some(Call::Known(name)) if !PURE.contains(&name));
        let imports: Vec<u32> = (0..module.imports.len()).filter(|&i| live[i] && asks(i)).map(|i| i as u32).collect();
        if imports.is_empty() {
            return Self::default();
        }
        let (funcs, types) = calls.leading_to(module, live, imports);
        Asks { funcs, types }
    }

    pub fn func(&self, func: u32) -> bool {
        self.funcs.get(func as usize).is_some_and(|&asks| asks)
    }

    pub fn ty(&self, canonical: u32) -> bool {
        self.types.get(canonical as usize).is_some_and(|&asks| asks)
    }
}
