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
    services::{self, Asks},
};
use std::{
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
    /// Rebuild the nesting of every function, not only of those that nest too deeply for Blood. For testing.
    pub restructure: bool,
    /// Trap on every access beyond the current size of the memory, as WebAssembly demands. Slower.
    pub strict: bool,
    /// The program has nothing below this address, which is at most [`MAX_UNUSED`].
    pub low_memory_unused: u32,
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
    /// Functions that must not be inlined; see [`Calls::break_circles`].
    pub outlined: Vec<bool>,
    /// The same for dispatchers, by canonical type; see [`Calls::break_table_circles`].
    pub outlined_tables: Vec<bool>,
    /// Functions to inline wherever they are called; see [`Calls::inlined`].
    pub inlined: Vec<bool>,
    /// Functions that need an `f`; see [`Calls::through_f`].
    pub through_f: Vec<bool>,
    /// The services that functions need.
    pub asks: Asks,
}

/// More is of no use: hardly any index is known to stay below a larger number.
pub const MAX_UNUSED: u32 = 65536;

/// Wasm bytes of live functions that go into one file, which is also the unit of work. Small enough to balance threads
/// and to stay far below the 16 MiB that Blood accepts, large enough to keep the number of files low.
const FILE_INPUT: usize = 64 << 10;

/// The number of a file, its text, and the functions in it that could not be translated.
type File = (usize, String, Vec<(u32, Unsupported)>);

pub fn translate(wasm: &[u8], options: &Options, write: &mut dyn FnMut(&str, &str) -> std::io::Result<()>) -> Result<Report, Error> {
    let module = Module::parse(wasm)?;
    let calls = Calls::collect(&module);
    let (allocator, family, allocator_note) = choose_allocator(&module, &calls, options)?;
    let mut calls = calls;
    family.members().for_each(|(_, f)| calls.cut(f));
    let (live, indirect) = calls.live(&module);
    let outlined = calls.break_circles(&module, &live);
    let inlined = calls.inlined(&module, &live, &outlined);
    let outlined_tables = calls.break_table_circles(&module, &live);
    let through_f = calls.through_f(&module, &live);
    let asks = Asks::find(&module, &calls, &live);
    let plan = Plan { module: &module, options, allocator, family, live, indirect, outlined, outlined_tables, inlined, through_f, asks };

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
        imports: (0..module.imported() as usize).filter(|&f| live[f] && !package::is_notice(&module, f) && !services::has(&module, f)).count(),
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
    let files = split(plan);
    let next = AtomicUsize::new(0);
    let threads = plan.options.threads.clamp(1, files.len().max(1));
    std::thread::scope(|scope| {
        let (send, receive) = sync_channel::<Result<File, Error>>(threads * 2);
        for _ in 0..threads {
            let (send, files, next) = (send.clone(), &files, &next);
            // Emission recurses over nested blocks, and generated wasm nests thousands of them.
            let worker = std::thread::Builder::new().stack_size(512 << 20);
            worker.spawn_scoped(scope, move || {
                let mut scratch = Scratch::default();
                loop {
                    let index = next.fetch_add(1, Relaxed);
                    let Some((range, size)) = files.get(index) else { return };
                    let file = translate_file(plan, range.clone(), *size, &mut scratch);
                    let failed = file.is_err();
                    // The receiver is gone once writing failed.
                    if send.send(file.map(|(text, bad)| (index, text, bad))).is_err() || failed {
                        return;
                    }
                }
            })?;
        }
        drop(send);

        let mut unsupported = vec![];
        for file in receive {
            let (index, text, bad) = file?;
            unsupported.extend(bad);
            // Without a live function there is nothing to write, but every function has been validated.
            if files[index].1 > 0 {
                write(&format!("code_{index}.blood"), &text)?;
            }
        }
        // Files arrive in any order; messages must not depend on scheduling.
        unsupported.sort_unstable_by_key(|u| u.0);
        Ok(unsupported)
    })
}

/// The functions of each file, with the size of the live ones.
fn split(plan: &Plan) -> Vec<(Range<u32>, usize)> {
    let first = plan.module.imported();
    let (mut files, mut start, mut size) = (vec![], first, 0);
    for (end, body) in (first + 1..).zip(&plan.module.bodies) {
        if plan.live[end as usize - 1] {
            size += body.len();
        }
        if size >= FILE_INPUT || end == plan.module.funcs.len() as u32 {
            files.push((start..end, size));
            (start, size) = (end, 0);
        }
    }
    files
}

/// What a worker keeps from function to function, so that translating one allocates nothing.
#[derive(Default)]
struct Scratch {
    ir: Storage,
    validator: FuncValidatorAllocations,
    lower: lower::Buffers,
    emit: emit::Buffers,
}

fn translate_file(plan: &Plan, funcs: Range<u32>, size: usize, scratch: &mut Scratch) -> Result<(String, Vec<(u32, Unsupported)>), Error> {
    // Enough for nearly every file. Memory that is not written to costs nothing.
    let mut out = String::with_capacity(size * 8 + 4096);
    out.push_str(&package::header(plan));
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
            emit::emit(ir, plan, func, &function, emit, &mut out);
            Ok(())
        });
        if let Err(why) = result {
            package::write_trap(plan, func, why, &mut out);
            unsupported.push((func, why));
        }
    }
    Ok((out, unsupported))
}
