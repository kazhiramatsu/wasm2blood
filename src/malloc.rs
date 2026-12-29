//! Finds the module's `malloc` family and checks that replacing it is safe.

use crate::{
    calls::{Calls, roots},
    ir::Ty::I32,
    module::Module,
};

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Family {
    pub malloc: Option<u32>,
    pub free: Option<u32>,
    pub calloc: Option<u32>,
    pub realloc: Option<u32>,
}

impl Family {
    pub fn members(&self) -> impl Iterator<Item = (&'static str, u32)> + use<> {
        [("malloc", self.malloc), ("free", self.free), ("calloc", self.calloc), ("realloc", self.realloc)].into_iter().filter_map(|(name, f)| Some((name, f?)))
    }

    /// Parses `malloc=75,free=78,calloc=80,realloc=81`.
    pub fn parse(text: &str) -> Option<Family> {
        let mut family = Family::default();
        for part in text.split(',') {
            let (name, index) = part.split_once('=')?;
            let slot = match name.trim() {
                "malloc" => &mut family.malloc,
                "free" => &mut family.free,
                "calloc" => &mut family.calloc,
                "realloc" => &mut family.realloc,
                _ => return None,
            };
            *slot = Some(index.trim().parse().ok()?);
        }
        Some(family)
    }
}

/// Shared with the rest of the program by every libc, and independent of allocator state.
const STATELESS: [&str; 6] = ["memcpy", "memmove", "memset", "abort", "__wasi_proc_exit", "__errno_location"];

/// The family if every member is known and nothing else touches the original allocator; otherwise the reason.
pub fn find(module: &Module, calls: &Calls, given: Option<Family>) -> Result<Family, String> {
    let family = match given {
        Some(family) => family,
        None => by_name(module)?,
    };
    if family.malloc.is_none() || family.free.is_none() {
        return Err("both malloc and free are needed".into());
    }
    for (name, func) in family.members() {
        let defined = (module.imported()..module.funcs.len() as u32).contains(&func);
        if !defined {
            return Err(format!("{name} (#{func}) is not a function defined in this module"));
        }
        let ty = module.func_type(func);
        let (params, result) = match name {
            "malloc" => (1, Some(I32)),
            "free" => (1, None),
            _ => (2, Some(I32)),
        };
        if ty.unsupported || ty.params != vec![I32; params] || ty.result != result {
            return Err(format!("{name} (#{func}) has an unexpected signature"));
        }
    }

    // What only the old allocator used becomes dead. Anything of it that stays alive may share its state.
    let members: Vec<u32> = family.members().map(|m| m.1).collect();
    let inside = calls.reachable(members.iter().copied());
    let mut without = calls.clone();
    members.iter().for_each(|&f| without.callees[f as usize].clear());
    let alive = without.reachable(roots(module));
    for func in module.imported()..module.funcs.len() as u32 {
        if !inside[func as usize] || !alive[func as usize] || members.contains(&func) {
            continue;
        }
        match module.names.get(&func) {
            Some(name) if STATELESS.contains(&name.as_str()) => {}
            // The user vouched for the family, and without names there is nothing to check against.
            None if given.is_some() => {}
            _ => return Err(format!("{} belongs to the original allocator but is also used elsewhere", module.describe(func))),
        }
    }
    Ok(family)
}

fn by_name(module: &Module) -> Result<Family, String> {
    let named = |name: &str| {
        let exported = module.exports.iter().find(|e| e.0 == name).map(|e| e.1);
        module.names.iter().filter(|n| n.1 == name).map(|n| *n.0).min().or(exported)
    };
    let family = Family { malloc: named("malloc"), free: named("free"), calloc: named("calloc"), realloc: named("realloc") };
    if family.malloc.is_none() || family.free.is_none() {
        return Err("no malloc and free found by name".into());
    }
    if !module.has_names && (family.calloc.is_none() || family.realloc.is_none()) {
        return Err("the module has no name section, so malloc, free, calloc and realloc cannot all be identified".into());
    }
    Ok(family)
}
