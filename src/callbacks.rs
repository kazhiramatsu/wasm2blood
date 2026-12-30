//! Libraries wrapped by goccy's wasmify call methods that the host implements through an import, `wasmify.callback_invoke`.
//! The output implements it on top of a service, `Callbacks`, that the caller provides.

use crate::{ir::Ty, module::Module};

pub const RUNTIME: &str = include_str!("../runtime/callbacks.blood");

/// For such an import, the exported function that gives the memory for an answer.
pub fn allocator(module: &Module, import: usize) -> Option<u32> {
    let i = &module.imports[import];
    let ty = module.func_type(import as u32);
    if (&*i.module, &*i.name) != ("wasmify", "callback_invoke") || ty.params != [Ty::I32; 4] || ty.result != Some(Ty::I64) {
        return None;
    }
    let func = module.exports.iter().find(|e| e.0 == "wasm_alloc")?.1;
    let ty = module.func_type(func);
    (ty.params == [Ty::I32] && ty.result == Some(Ty::I32)).then_some(func)
}
