//! What a caller has to provide: the services that functions of the module come to, by themselves or through others.

use crate::{
    callbacks,
    calls::Calls,
    module::Module,
    wasi::{self, Call},
};

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Needs {
    pub callbacks: bool,
    pub wasi: bool,
}

impl Needs {
    /// The end of a signature.
    pub fn clause(self) -> &'static str {
        match (self.callbacks, self.wasi) {
            (false, false) => "",
            (true, false) => " needs { Callbacks }",
            (false, true) => " needs { Wasi }",
            (true, true) => " needs { Callbacks, Wasi }",
        }
    }

    pub fn and(self, other: Self) -> Self {
        Needs { callbacks: self.callbacks || other.callbacks, wasi: self.wasi || other.wasi }
    }
}

/// Which functions, and which types of indirect calls, come to a service. Both lists are empty if none does.
#[derive(Default)]
struct Reached {
    funcs: Vec<bool>,
    types: Vec<bool>,
}

#[derive(Default)]
pub struct Asks {
    callbacks: Reached,
    wasi: Reached,
}

impl Asks {
    pub fn find(module: &Module, calls: &Calls, live: &[bool]) -> Self {
        let imports = |asks: &dyn Fn(usize) -> bool| (0..module.imports.len()).filter(|&i| live[i] && asks(i)).map(|i| i as u32).collect();
        let reached = |targets: Vec<u32>| {
            if targets.is_empty() {
                return Reached::default();
            }
            let (funcs, types) = calls.leading_to(module, live, targets);
            Reached { funcs, types }
        };
        let answered: Vec<u32> = imports(&|i| callbacks::allocator(module, i).is_some());
        let mut targets = imports(&|i| matches!(wasi::call(module, i), Some(Call::Known(name)) if !wasi::PURE.contains(&name)));
        let mut wasi = reached(targets.clone());
        // An answer needs memory, which is a call that the module does not show.
        if answered.iter().any(|&i| callbacks::allocator(module, i as usize).is_some_and(|func| wasi.funcs.get(func as usize) == Some(&true))) {
            targets.extend(&answered);
            wasi = reached(targets);
        }
        Asks { callbacks: reached(answered), wasi }
    }

    pub fn func(&self, func: u32) -> Needs {
        let asks = |r: &Reached| r.funcs.get(func as usize).is_some_and(|&asks| asks);
        Needs { callbacks: asks(&self.callbacks), wasi: asks(&self.wasi) }
    }

    pub fn ty(&self, canonical: u32) -> Needs {
        let asks = |r: &Reached| r.types.get(canonical as usize).is_some_and(|&asks| asks);
        Needs { callbacks: asks(&self.callbacks), wasi: asks(&self.wasi) }
    }
}

/// Whether the output implements an import itself.
pub fn has(module: &Module, import: usize) -> bool {
    wasi::call(module, import).is_some() || callbacks::allocator(module, import).is_some()
}
