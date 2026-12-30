//! Translates a WebAssembly module into a Blood source package.

mod callbacks;
pub mod calls;
mod emit;
pub mod ir;
mod lower;
pub mod malloc;
pub mod module;
mod package;
mod reader;
mod services;
mod structure;
mod translate;
mod wasi;

pub use package::GENERATED;
pub use translate::{Allocator, MAX_UNUSED, Options, Report, translate};

#[derive(Debug)]
pub struct Error(String);

impl Error {
    pub fn new(message: impl Into<String>) -> Self {
        Error(message.into())
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl From<wasmparser::BinaryReaderError> for Error {
    fn from(e: wasmparser::BinaryReaderError) -> Self {
        Error(format!("invalid wasm: {e}"))
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error(e.to_string())
    }
}
