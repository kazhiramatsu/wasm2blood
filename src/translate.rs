//! Runs lowering and emission over all live functions in parallel and hands finished files to a sink.

use crate::{
    Error,
    calls::Calls,
    emit,
    ir::Storage,
    lower::{self, lower},
    malloc::{self, Family},
    module::Module,
    package,
    reader::Unsupported,
};
use std::{
    collections::BTreeMap,
    ops::Range,
    sync::{
        atomic::{AtomicUsize, Ordering::Relaxed},
        mpsc::sync_channel,
    },
};
use wasmparser::FuncValidatorAllocations;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Allocator {
    /// Replace `malloc` with the reclaiming arena when that is provably safe, else keep the module's own.
    #[default]
    Auto,
    /// The plain bump arena: `free` does nothing and the caller resets it.
    Fast,
    /// Always keep the module's own allocator.
    Original,
}

pub struct Options {
    /// Blood namespace and package name.
    pub name: String,
    pub allocator: Allocator,
    /// The `malloc` family by function index, for modules without names.
    pub family: Option<Family>,
    pub threads: usize,
    /// Turn functions that cannot be translated into traps instead of failing.
    pub allow_unsupported: bool,
    /// Write every function as a state machine, not only those that nest too deeply for Blood. For testing.
    pub state_machines: bool,
    /// Trap on every access beyond the current size of the memory, as WebAssembly demands. Slower.
    pub strict: bool,
}

pub struct Report {
    pub functions: usize,
    pub dead: usize,
    pub unsupported: Vec<String>,
    /// The allocator in use and, if the module's own was kept, why.
    pub allocator: Allocator,
    pub allocator_note: String,
    pub imports: usize,
    pub bytes: usize,
}

/// Everything decided before function bodies are generated.
pub(crate) struct Plan<'a> {
    pub module: &'a Module<'a>,
    pub options: &'a Options,
    pub allocator: Allocator,
    pub family: Family,
    pub live: Vec<bool>,
    /// Canonical types that need a `call_indirect` dispatcher.
    pub indirect: Vec<u32>,
}

/// Wasm bytes per unit of work. Small enough to balance threads, large enough to make hand-offs cheap.
const CHUNK: usize = 32 << 10;
/// Blood rejects source files above 16 MiB.
const FILE: usize = 4 << 20;

type Chunk = (usize, String, Vec<(u32, Unsupported)>);

pub fn translate(wasm: &[u8], options: &Options, write: &mut dyn FnMut(&str, &str) -> std::io::Result<()>) -> Result<Report, Error> {
    let module = Module::parse(wasm)?;
    let calls = Calls::collect(&module);
    let (allocator, family, allocator_note) = choose_allocator(&module, &calls, options)?;
    let mut calls = calls;
    family.members().for_each(|(_, f)| calls.cut(f));
    let (live, indirect) = calls.live(&module);
    let plan = Plan { module: &module, options, allocator, family, live, indirect };

    let mut bytes = 0;
    let mut write = |name: &str, text: &str| {
        bytes += text.len();
        write(name, text)
    };
    package::write_support(&plan, &mut write)?;
    let unsupported = write_functions(&plan, &mut write)?;
    let unsupported: Vec<String> = unsupported.iter().map(|(f, why)| format!("function {}: {why}", module.describe(*f))).collect();
    if !unsupported.is_empty() && !options.allow_unsupported {
        let shown = unsupported[..unsupported.len().min(10)].join("\n  ");
        return Err(Error::new(format!("{} function(s) cannot be translated:\n  {shown}", unsupported.len())));
    }
    let defined = module.imported() as usize..module.funcs.len();
    let live = &plan.live;
    Ok(Report {
        functions: defined.clone().filter(|&f| live[f]).count(),
        dead: defined.filter(|&f| !live[f]).count(),
        imports: (0..module.imported() as usize).filter(|&f| live[f] && !package::is_notice(&module, f)).count(),
        unsupported,
        allocator,
        allocator_note,
        bytes,
    })
}

fn choose_allocator(module: &Module, calls: &Calls, options: &Options) -> Result<(Allocator, Family, String), Error> {
    if options.allocator == Allocator::Original {
        return Ok((Allocator::Original, Family::default(), "requested".into()));
    }
    match malloc::find(module, calls, options.family) {
        Ok(family) => Ok((options.allocator, family, String::new())),
        // Silently falling back would hide that an explicit request had no effect.
        Err(why) if options.allocator == Allocator::Fast => Err(Error::new(format!("--fast needs to replace malloc: {why}"))),
        Err(why) if options.family.is_some() => Err(Error::new(why)),
        Err(why) => Ok((Allocator::Original, Family::default(), why)),
    }
}

fn write_functions(plan: &Plan, write: &mut dyn FnMut(&str, &str) -> std::io::Result<()>) -> Result<Vec<(u32, Unsupported)>, Error> {
    let chunks = split(plan.module);
    let next = AtomicUsize::new(0);
    let threads = plan.options.threads.clamp(1, chunks.len().max(1));
    std::thread::scope(|scope| {
        let (send, receive) = sync_channel::<Result<Chunk, Error>>(threads * 2);
        for _ in 0..threads {
            let (send, chunks, next) = (send.clone(), &chunks, &next);
            // Emission recurses over nested blocks, and generated wasm nests thousands of them.
            let worker = std::thread::Builder::new().stack_size(512 << 20);
            worker.spawn_scoped(scope, move || {
                let mut scratch = Scratch::default();
                loop {
                    let index = next.fetch_add(1, Relaxed);
                    let Some(range) = chunks.get(index) else { return };
                    let chunk = translate_chunk(plan, range.clone(), &mut scratch);
                    let failed = chunk.is_err();
                    // The receiver is gone once writing failed.
                    if send.send(chunk.map(|(text, bad)| (index, text, bad))).is_err() || failed {
                        return;
                    }
                }
            })?;
        }
        drop(send);

        // Chunks arrive in any order; files must not depend on scheduling.
        let mut waiting = BTreeMap::new();
        let (mut expected, mut file, mut files) = (0, String::new(), 0);
        let mut unsupported = vec![];
        let mut flush = |file: &mut String| {
            let name = format!("code_{files}.blood");
            files += 1;
            let result = write(&name, file);
            file.clear();
            result
        };
        for chunk in receive {
            let (index, text, bad) = chunk?;
            waiting.insert(index, (text, bad));
            while let Some((text, bad)) = waiting.remove(&expected) {
                expected += 1;
                unsupported.extend(bad);
                if file.is_empty() {
                    file.push_str(&package::header(plan));
                }
                file.push_str(&text);
                if file.len() >= FILE {
                    flush(&mut file)?;
                }
            }
        }
        if !file.is_empty() {
            flush(&mut file)?;
        }
        Ok(unsupported)
    })
}

fn split(module: &Module) -> Vec<Range<u32>> {
    let first = module.imported();
    let (mut chunks, mut start, mut size) = (vec![], first, 0);
    for (i, body) in module.bodies.iter().enumerate() {
        size += body.len();
        let end = first + i as u32 + 1;
        if size >= CHUNK || end == module.funcs.len() as u32 {
            chunks.push(start..end);
            (start, size) = (end, 0);
        }
    }
    chunks
}

/// What a worker keeps from function to function, so that translating one allocates nothing.
#[derive(Default)]
struct Scratch {
    ir: Storage,
    validator: FuncValidatorAllocations,
    lower: lower::Buffers,
    emit: emit::Buffers,
}

fn translate_chunk(plan: &Plan, funcs: Range<u32>, scratch: &mut Scratch) -> Result<(String, Vec<(u32, Unsupported)>), Error> {
    // Enough for nearly every chunk. Memory that is not written to costs nothing.
    let bytes: usize = funcs.clone().filter_map(|f| plan.module.bodies.get((f - plan.module.imported()) as usize)).map(|b| b.len()).sum();
    let mut out = String::with_capacity(bytes * 8 + 4096);
    let mut unsupported = vec![];
    for func in funcs {
        plan.module.validate(func, &mut scratch.validator)?;
        if !plan.live[func as usize] {
            continue;
        }
        if let Some((name, _)) = plan.family.members().find(|m| m.1 == func) {
            package::write_allocator_call(plan, name, func, &mut out);
            continue;
        }
        let Scratch { ir, lower: buffers, emit, .. } = scratch;
        let result = ir.scope(|ir| {
            let function = lower(ir, buffers, plan.module, func)?;
            emit::emit(ir, plan.module, func, &function, plan.options, emit, &mut out);
            Ok(())
        });
        if let Err(why) = result {
            package::write_trap(plan, func, why, &mut out);
            unsupported.push((func, why));
        }
    }
    Ok((out, unsupported))
}
