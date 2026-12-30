//! The parts of a wasm module that code generation needs.

use crate::{Error, ir::Ty, reader::Reader};
use std::collections::HashMap;
use wasmparser::{
    ConstExpr, DataKind, ElementItems, ElementKind, ExternalKind, FuncToValidate, FuncValidatorAllocations, FunctionBody, KnownCustom, Name, Operator, Parser,
    Payload, TypeRef, ValType, ValidPayload, Validator, ValidatorResources, WasmFeatures,
};

#[derive(PartialEq, Eq, Hash, Clone, Default, Debug)]
pub struct FuncType {
    pub params: Vec<Ty>,
    pub result: Option<Ty>,
    /// Uses a type this version cannot express (v128, references, several results).
    pub unsupported: bool,
}

pub struct Import {
    pub module: String,
    pub name: String,
}

pub struct Global {
    pub ty: Ty,
    /// Raw bits of the initial value.
    pub init: u64,
}

#[derive(Default)]
pub struct Module<'a> {
    pub types: Vec<FuncType>,
    /// Maps a type index to the first structurally equal one.
    pub canonical: Vec<u32>,
    /// Canonical type index of every function, imports first.
    pub funcs: Vec<u32>,
    pub imports: Vec<Import>,
    pub globals: Vec<Global>,
    pub bodies: Vec<&'a [u8]>,
    to_validate: Vec<(FuncToValidate<ValidatorResources>, FunctionBody<'a>)>,
    pub memory: (u64, Option<u64>),
    /// The filled entries: index and function, by index.
    pub table: Vec<(u32, u32)>,
    pub data: Vec<(u32, &'a [u8])>,
    pub exports: Vec<(String, u32)>,
    pub start: Option<u32>,
    /// From the name section, if the module has one.
    pub names: HashMap<u32, &'a str>,
    pub has_names: bool,
    /// Functions whose address escapes: table entries and declared elements.
    pub referenced: Vec<u32>,
}

impl<'a> Module<'a> {
    pub fn func_type(&self, func: u32) -> &FuncType {
        &self.types[self.funcs[func as usize] as usize]
    }

    pub fn imported(&self) -> u32 {
        self.imports.len() as u32
    }

    /// A name for messages: the debug name, an export name, or the index.
    pub fn describe(&self, func: u32) -> String {
        let export = || self.exports.iter().find(|e| e.1 == func).map(|e| e.0.clone());
        self.names.get(&func).map(|name| name.to_string()).or_else(export).map_or(format!("#{func}"), |name| format!("#{func} ({name})"))
    }

    pub fn body(&self, func: u32) -> Option<Reader<'a>> {
        self.bodies.get(func.checked_sub(self.imported())? as usize).map(|b| Reader::new(b))
    }

    /// Checks one body. Lowering relies on this, and it runs on the worker threads.
    pub fn validate(&self, func: u32, allocations: &mut FuncValidatorAllocations) -> Result<(), Error> {
        let (f, body) = &self.to_validate[(func - self.imported()) as usize];
        let f = FuncToValidate { resources: f.resources.clone(), index: f.index, ty: f.ty, features: f.features };
        let mut validator = f.into_validator(std::mem::take(allocations));
        validator.validate(body)?;
        *allocations = validator.into_allocations();
        Ok(())
    }

    /// Reads and validates everything except function bodies; see [`Module::validate`].
    pub fn parse(wasm: &'a [u8]) -> Result<Self, Error> {
        let mut m = Module::default();
        let mut memories = 0;
        let mut tables = 0;
        let mut table_size = 0;
        // With 64-bit memories enabled, the limits of 32-bit ones could be written in more bytes than wasm allows.
        let features = WasmFeatures::all().difference(WasmFeatures::MEMORY64);
        let mut validator = Validator::new_with_features(features);
        let mut parser = Parser::new(0);
        parser.set_features(features);
        for payload in parser.parse_all(wasm) {
            let payload = payload?;
            if let ValidPayload::Func(func, body) = validator.payload(&payload)? {
                m.to_validate.push((func, body));
            }
            match payload {
                Payload::TypeSection(types) => {
                    for ty in types.into_iter_err_on_gc_types() {
                        let ty = ty?;
                        let mut unsupported = ty.results().len() > 1;
                        let mut convert = |t: &ValType| {
                            value_type(*t).unwrap_or_else(|| {
                                unsupported = true;
                                Ty::I64
                            })
                        };
                        let params = ty.params().iter().map(&mut convert).collect();
                        let result = ty.results().first().map(&mut convert);
                        let ty = FuncType { params, result, unsupported };
                        let first = m.types.iter().position(|t| *t == ty).unwrap_or(m.types.len());
                        m.canonical.push(first as u32);
                        m.types.push(ty);
                    }
                }
                Payload::ImportSection(imports) => {
                    for import in imports.into_imports() {
                        let import = import?;
                        let TypeRef::Func(ty) = import.ty else {
                            return Err(Error::new(format!("import {}.{} is not a function", import.module, import.name)));
                        };
                        m.funcs.push(m.canonical[ty as usize]);
                        m.imports.push(Import { module: import.module.into(), name: import.name.into() });
                    }
                }
                Payload::FunctionSection(funcs) => {
                    for ty in funcs {
                        m.funcs.push(m.canonical[ty? as usize]);
                    }
                }
                Payload::TableSection(section) => {
                    tables += section.count();
                    if let Some(table) = section.into_iter().next() {
                        table_size = table?.ty.initial;
                    }
                }
                Payload::MemorySection(section) => {
                    for memory in section {
                        let memory = memory?;
                        if memory.memory64 || memory.shared {
                            return Err(Error::new("64-bit and shared memories are not supported"));
                        }
                        m.memory = (memory.initial, memory.maximum);
                        memories += 1;
                    }
                }
                Payload::GlobalSection(section) => {
                    for global in section {
                        let global = global?;
                        if global.ty.shared {
                            return Err(Error::new("shared globals are not supported"));
                        }
                        let ty = value_type(global.ty.content_type).ok_or_else(|| Error::new("global of an unsupported type"))?;
                        let init = m.constant(&global.init_expr)?;
                        m.globals.push(Global { ty, init });
                    }
                }
                Payload::ExportSection(section) => {
                    for export in section {
                        let export = export?;
                        if export.kind == ExternalKind::Func {
                            m.exports.push((export.name.into(), export.index));
                        }
                    }
                }
                Payload::StartSection { func, .. } => m.start = Some(func),
                Payload::ElementSection(section) => {
                    for element in section {
                        let element = element?;
                        let ElementItems::Functions(funcs) = element.items else {
                            return Err(Error::new("element segments with expressions are not supported"));
                        };
                        let first = m.referenced.len();
                        m.referenced.reserve(funcs.count() as usize);
                        for func in funcs {
                            m.referenced.push(func?);
                        }
                        if let ElementKind::Active { offset_expr, .. } = element.kind {
                            let at = m.constant(&offset_expr)? as u32;
                            if tables == 1 && at as u64 + (m.referenced.len() - first) as u64 > table_size {
                                return Err(Error::new("an element segment does not fit in the table"));
                            }
                            m.table.extend(m.referenced[first..].iter().enumerate().map(|(i, &f)| (at + i as u32, f)));
                        }
                    }
                    // Later segments overwrite earlier ones.
                    m.table.reverse();
                    m.table.sort_by_key(|e| e.0);
                    m.table.dedup_by_key(|e| e.0);
                }
                // Each body takes at least two bytes, so a damaged count cannot ask for much.
                Payload::CodeSectionStart { count, .. } => {
                    let count = (count as usize).min(wasm.len() / 2);
                    m.bodies.reserve_exact(count);
                    m.to_validate.reserve_exact(count);
                }
                Payload::CodeSectionEntry(body) => m.bodies.push(body.as_bytes()),
                Payload::DataSection(section) => {
                    for data in section {
                        let data = data?;
                        let DataKind::Active { offset_expr, .. } = data.kind else {
                            return Err(Error::new("passive data segments are not supported"));
                        };
                        let at = m.constant(&offset_expr)? as u32;
                        if at as u64 + data.data.len() as u64 > m.memory.0 << 16 {
                            return Err(Error::new("a data segment does not fit in the initial memory"));
                        }
                        m.data.push((at, data.data));
                    }
                }
                Payload::CustomSection(section) => {
                    if let KnownCustom::Name(names) = section.as_known() {
                        m.has_names = true;
                        // A damaged name section is not an error: names are only hints.
                        for name in names.into_iter().flatten() {
                            if let Name::Function(funcs) = name {
                                m.names.extend(funcs.into_iter().flatten().map(|n| (n.index, n.name)));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if memories > 1 || tables > 1 {
            return Err(Error::new("several memories or tables are not supported"));
        }
        Ok(m)
    }

    fn constant(&self, expr: &ConstExpr) -> Result<u64, Error> {
        let mut value = None;
        for op in expr.get_operators_reader() {
            value = Some(match op? {
                Operator::I32Const { value } => value as u32 as u64,
                Operator::I64Const { value } => value as u64,
                Operator::F32Const { value } => value.bits() as u64,
                Operator::F64Const { value } => value.bits(),
                Operator::GlobalGet { global_index } => self.globals[global_index as usize].init,
                Operator::End => break,
                _ => return Err(Error::new("unsupported constant expression")),
            });
        }
        value.ok_or_else(|| Error::new("empty constant expression"))
    }
}

fn value_type(ty: ValType) -> Option<Ty> {
    match ty {
        ValType::I32 => Some(Ty::I32),
        ValType::I64 => Some(Ty::I64),
        ValType::F32 => Some(Ty::F32),
        ValType::F64 => Some(Ty::F64),
        _ => None,
    }
}
