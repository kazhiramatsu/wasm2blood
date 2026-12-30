//! Runs the official WebAssembly tests: translates their modules, builds them with Blood and compares every answer.
//!
//! A trap ends a Blood program, so a program is started again for each command that traps, without that command.

use crate::{
    Result, fail,
    tools::{SPEC, Tools, run as run_command},
};
use std::{
    collections::{BTreeMap, HashMap},
    fmt::Write as _,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};
use wasm2blood::{Allocator, Options, ir::Ty, module::Module, translate};
use wasmparser::{Parser, Payload, Validator, WasmFeatures};
use wast::{
    QuoteWat, QuoteWatTest, Wast, WastArg, WastDirective, WastExecute, WastInvoke, WastRet,
    core::{NanPattern, WastArgCore, WastRetCore},
    lexer::Lexer,
    parser::{self, ParseBuffer},
};

/// A way to translate the modules.
pub struct Mode {
    pub name: &'static str,
    strict: bool,
    restructure: bool,
    state_machines: bool,
    low_memory_unused: u32,
}

const NORMAL: Mode = Mode { name: "normal", strict: false, restructure: false, state_machines: false, low_memory_unused: 0 };

pub const MODES: [Mode; 5] = [
    Mode { name: "strict", strict: true, ..NORMAL },
    NORMAL,
    Mode { name: "restructured", strict: true, restructure: true, ..NORMAL },
    Mode { name: "state_machines", strict: true, restructure: true, state_machines: true, ..NORMAL },
    // The random modules do use that memory, but none of their addresses wraps around.
    Mode { name: "low_memory_unused", low_memory_unused: 65536, ..NORMAL },
];

/// Where the numbers of the last run are.
pub fn results(tools: &Tools, group: &str) -> PathBuf {
    tools.root.join(format!("target/harness/{group}.tsv"))
}

/// Where random modules and what wasmtime answered are, as test files.
pub fn generated(tools: &Tools) -> PathBuf {
    tools.root.join("target/harness/fuzz")
}

pub fn generate(tools: &Tools, seed: u64, count: usize) -> Result<()> {
    let dir = generated(tools);
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    let mut command = Command::new("cargo");
    command.args(["run", "--release", "--manifest-path"]).arg(tools.root.join("fuzz/Cargo.toml"));
    // Not in the main target directory, where a build with other features would replace files.
    command.env("CARGO_TARGET_DIR", tools.root.join("target/fuzz")).current_dir(&tools.root);
    run_command(command.arg("--").args([seed.to_string(), count.to_string()]).arg(&dir))
}

/// Differences that the normal mode accepts to be faster.
const UNCHECKED: &str = "by design: access beyond the memory's size, but within 4 GiB";
const SIGNALING: &str = "by design: a NaN that stays signaling";
/// Blood may turn a function that calls itself into a loop. How deep calls may nest is up to each implementation.
const LOOPED: &str = "by design: recursion that needs no stack";

/// Packages built into one program.
const BATCH: usize = 24;
/// Commands in one Blood function.
const CHUNK: usize = 40;
const TIMEOUT: Duration = Duration::from_secs(30);
/// Recursion without end runs out of stack in far less time than this, unless it became a loop.
const RECURSION_TIMEOUT: Duration = Duration::from_secs(3);
const ENDLESS: &str = "crash: does not end";

enum Expect {
    /// Bits of the result under a mask, or nothing for a function without a result.
    Bits(Option<(u64, u64)>),
    Trap,
    /// An access beyond the current size of the memory.
    OutOfBounds,
    /// Runs out of stack: a trap of its own, or a crash of the program. If it became a loop, it may also end, or never.
    Exhaustion,
    Anything,
}

struct Call {
    line: usize,
    code: String,
    /// Whether `code` is a number to print.
    answers: bool,
    expect: Expect,
}

/// One module with the commands that use it. Nothing is shared between modules, so each gets its own process.
struct Unit {
    file: String,
    line: usize,
    /// Creating the instance has to trap.
    refuses: bool,
    files: Vec<(String, String)>,
    calls: Vec<Call>,
}

#[derive(Default)]
pub struct Outcome {
    pub passed: usize,
    pub failures: Vec<String>,
    /// How many accesses beyond the size of the memory were tested, and how many of them trapped.
    pub accesses: usize,
    pub stopped: usize,
    /// Why something was not tested, and how many assertions that were.
    pub skipped: BTreeMap<String, usize>,
}

impl Outcome {
    fn check(&mut self, ok: bool, message: impl FnOnce() -> String) {
        if ok { self.passed += 1 } else { self.failures.push(message()) }
    }

    fn skip(&mut self, why: impl Into<String>) {
        *self.skipped.entry(why.into()).or_default() += 1;
    }

    fn add(&mut self, other: Outcome) {
        self.passed += other.passed;
        self.failures.extend(other.failures);
        self.accesses += other.accesses;
        self.stopped += other.stopped;
        other.skipped.into_iter().for_each(|(why, n)| *self.skipped.entry(why).or_default() += n);
    }
}

/// The official tests.
pub fn official(tools: &Tools) -> PathBuf {
    tools.dir.join("spec").join(SPEC).join("test/core")
}

/// All modules in a directory of test files, valid or not. A directory that does not exist has none.
pub fn modules(dir: &Path) -> Result<Vec<(String, Vec<u8>)>> {
    let mut found = vec![];
    for entry in fs::read_dir(dir).into_iter().flatten() {
        let path = entry?.path();
        if path.extension() != Some("wast".as_ref()) {
            continue;
        }
        let (name, text) = (path.file_stem().unwrap().to_string_lossy().into_owned(), fs::read_to_string(&path)?);
        let mut lexer = Lexer::new(&text);
        lexer.allow_confusing_unicode(true);
        let buffer = ParseBuffer::new_with_lexer(lexer)?;
        let wast: Wast = parser::parse(&buffer).map_err(|e| format!("{name}: {e}"))?;
        for directive in wast.directives {
            let line = directive.span().linecol_in(&text).0 + 1;
            let module = match directive {
                WastDirective::Module(module) => Some(module),
                WastDirective::AssertInvalid { module, .. } | WastDirective::AssertMalformed { module, .. } => Some(module),
                WastDirective::AssertUnlinkable { module, .. } => Some(QuoteWat::Wat(module)),
                WastDirective::AssertTrap { exec: WastExecute::Wat(module), .. } => Some(QuoteWat::Wat(module)),
                _ => None,
            };
            // Text that is no module at all has no binary form.
            if let Some(Ok(QuoteWatTest::Binary(wasm))) = module.map(|mut m| m.to_test()) {
                found.push((format!("{name}-{line}"), wasm));
            }
        }
    }
    Ok(found)
}

/// Runs the test files in `dir` that are named in `only`, or all of them.
pub fn run(tools: &Tools, mode: &Mode, dir: &Path, only: &[String]) -> Result<Outcome> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}. Run `cargo harness setup` first.", dir.display()))?
        .filter_map(|e| e.ok()?.file_name().into_string().ok()?.strip_suffix(".wast").map(String::from))
        .filter(|n| only.is_empty() || only.contains(n))
        .collect();
    names.sort();
    let (mut total, mut units, mut files) = (Outcome::default(), vec![], BTreeMap::new());
    for name in &names {
        let mut outcome = Outcome::default();
        units.extend(read(mode, name, &fs::read_to_string(dir.join(format!("{name}.wast")))?, &mut outcome)?);
        files.insert(name.clone(), outcome);
    }

    let work = tools.root.join("target/harness/spec").join(mode.name);
    if work.exists() {
        fs::remove_dir_all(&work)?;
    }
    let batches: Vec<&[Unit]> = units.chunks(BATCH).collect();
    let (next, results) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()).min(8) {
            scope.spawn(|| {
                while let Some(batch) = batches.get(next.fetch_add(1, Relaxed)) {
                    let id = batch.as_ptr() as usize;
                    let outcomes = self::batch(tools, mode, &work.join(format!("{id:x}")), batch);
                    results.lock().unwrap().push(outcomes);
                }
            });
        }
    });
    for outcomes in results.into_inner().unwrap() {
        for (file, outcome) in outcomes? {
            files.get_mut(&file).unwrap().add(outcome);
        }
    }
    println!("\n{:28} {:>7} {:>7} {:>7}", mode.name, "passed", "failed", "skipped");
    for (name, outcome) in files {
        println!("{name:28} {:7} {:7} {:7}", outcome.passed, outcome.failures.len(), outcome.skipped.values().sum::<usize>());
        total.add(outcome);
    }
    Ok(total)
}

// ---- reading a test file ----

/// Not an export: stands for a hash of the whole memory.
const MEMORY: &str = "$memory";
const LINKED: &str = "several modules linked together";

type Exports = HashMap<String, std::result::Result<(String, Option<Ty>), String>>;
type Loaded = std::result::Result<(usize, Exports), String>;

/// Modules that others import from change in ways that a translated package cannot follow.
fn linked(wasm: &[u8], registered: &HashMap<String, usize>, modules: &mut [Loaded]) {
    for payload in Parser::new(0).parse_all(wasm) {
        let Ok(Payload::ImportSection(section)) = payload else { continue };
        for import in section.into_imports().flatten() {
            if let Some(&target) = registered.get(import.module) {
                modules[target] = Err(LINKED.into());
            }
        }
    }
}

fn read(mode: &Mode, file: &str, text: &str, outcome: &mut Outcome) -> Result<Vec<Unit>> {
    let mut lexer = Lexer::new(text);
    lexer.allow_confusing_unicode(true);
    let buffer = ParseBuffer::new_with_lexer(lexer)?;
    let wast: Wast = parser::parse(&buffer).map_err(|e| format!("{file}: {e}"))?;
    let line = |span: wast::token::Span| span.linecol_in(text).0 + 1;

    let mut units: Vec<Unit> = vec![];
    // What each module's exports are called in Blood, or why there is no such module.
    let mut modules: Vec<Loaded> = vec![];
    let mut named: HashMap<String, usize> = HashMap::new();
    let mut registered: HashMap<String, usize> = HashMap::new();
    for directive in wast.directives {
        let at = line(directive.span());
        let mut call = |invoke: &WastInvoke, expect: &dyn Fn(Option<Ty>) -> Option<Expect>| {
            let target = match invoke.module {
                Some(id) => named.get(id.name()).copied(),
                None => modules.len().checked_sub(1),
            };
            let Some(target) = target else { return outcome.skip("unknown module") };
            let (unit, exports) = match &modules[target] {
                Ok(found) => found,
                Err(why) => return outcome.skip(why.clone()),
            };
            if invoke.name == MEMORY {
                let code = "fnv(PACKAGE.bytes(i, 0i32, PACKAGE.memory_pages(i) << 16i32))".into();
                units[*unit].calls.extend(expect(Some(Ty::I64)).map(|expect| Call { line: at, code, answers: true, expect }));
                return;
            }
            let (name, result) = match exports.get(invoke.name) {
                Some(Ok(export)) => export,
                Some(Err(why)) => {
                    let why = why.clone();
                    outcome.skip(why.clone());
                    // Without this change to a table, later commands would give other answers.
                    if why.contains("table") || why.contains("reference type operation") {
                        modules[target] = Err(why);
                    }
                    return;
                }
                None => return outcome.skip("not a function"),
            };
            let arguments: Option<String> = invoke.args.iter().map(argument).collect();
            let (Some(arguments), Some(expect)) = (arguments, expect(*result)) else { return outcome.skip("reference types") };
            let bits = match result {
                None => "",
                Some(Ty::I32) => ".to_u32().to_u64()",
                Some(Ty::I64) => ".to_u64()",
                Some(Ty::F32) => ".to_bits().to_u64()",
                Some(Ty::F64) => ".to_bits()",
            };
            units[*unit].calls.push(Call { line: at, code: format!("PACKAGE.{name}(mut i{arguments}){bits}"), answers: result.is_some(), expect });
        };
        match directive {
            WastDirective::Module(mut module) => {
                if let Some(id) = module.name() {
                    named.insert(id.name().into(), modules.len());
                }
                let wasm = module.encode()?;
                linked(&wasm, &registered, &mut modules);
                modules.push(match unit(mode, file, at, &wasm) {
                    Ok((unit, exports)) => {
                        units.push(unit);
                        Ok((units.len() - 1, exports))
                    }
                    Err(why) => Err(why),
                });
            }
            WastDirective::AssertInvalid { mut module, message, .. } | WastDirective::AssertMalformed { mut module, message, .. } => {
                match module.to_test() {
                    // The converter takes modules by the current rules, which allow more than those of version 2.0.
                    Ok(QuoteWatTest::Binary(wasm)) if Validator::new_with_features(WasmFeatures::WASM3).validate_all(&wasm).is_ok() => {
                        outcome.skip("valid since WebAssembly 3.0")
                    }
                    Ok(QuoteWatTest::Binary(wasm)) => {
                        let accepted = translate(&wasm, &options(mode), &mut |_, _| Ok(())).is_ok();
                        outcome.check(!accepted, || format!("{file}:{at}: accepted a module with \"{message}\""));
                    }
                    // Text is read by other people's tools.
                    _ => outcome.skip("text format"),
                }
            }
            WastDirective::Invoke(invoke) => call(&invoke, &|_| Some(Expect::Anything)),
            WastDirective::AssertReturn { exec: WastExecute::Invoke(invoke), results, .. } => call(&invoke, &|ty| bits(ty, &results)),
            WastDirective::AssertTrap { exec: WastExecute::Invoke(invoke), message, .. } => {
                call(&invoke, &|_| Some(if message.starts_with("out of bounds memory") { Expect::OutOfBounds } else { Expect::Trap }))
            }
            WastDirective::AssertExhaustion { call: invoke, .. } => call(&invoke, &|_| Some(Expect::Exhaustion)),
            WastDirective::AssertTrap { exec: WastExecute::Wat(module), .. } => {
                let wasm = QuoteWat::Wat(module).encode()?;
                linked(&wasm, &registered, &mut modules);
                match unit(mode, file, at, &wasm) {
                    Ok((unit, _)) => units.push(Unit { refuses: true, ..unit }),
                    // Segments that do not fit are noticed while translating.
                    Err(why) if why.contains("does not fit") => outcome.passed += 1,
                    Err(why) => outcome.skip(why),
                }
            }
            WastDirective::AssertReturn { .. } | WastDirective::AssertTrap { .. } => outcome.skip("exported globals"),
            WastDirective::AssertUnlinkable { .. } => outcome.skip(LINKED),
            WastDirective::Register { name, module, .. } => {
                let target = match module {
                    Some(id) => named.get(id.name()).copied(),
                    None => modules.len().checked_sub(1),
                };
                registered.extend(target.map(|t| (name.to_string(), t)));
            }
            _ => outcome.skip("other proposals"),
        }
    }
    Ok(units)
}

fn options(mode: &Mode) -> Options {
    Options {
        name: "PACKAGE".into(),
        allocator: Allocator::Original,
        family: None,
        threads: 1,
        allow_unsupported: true,
        restructure: mode.restructure,
        state_machines: mode.state_machines,
        strict: mode.strict,
        low_memory_unused: mode.low_memory_unused,
    }
}

fn unit(mode: &Mode, file: &str, line: usize, wasm: &[u8]) -> std::result::Result<(Unit, Exports), String> {
    let mut files = vec![];
    let mut write = |name: &str, text: &str| {
        files.push((name.to_string(), text.to_string()));
        Ok(())
    };
    let report = translate(wasm, &options(mode), &mut write).map_err(|e| reason(&e.to_string()))?;
    let module = Module::parse(wasm).map_err(|e| e.to_string())?;
    if module.imports.iter().any(|i| i.module != "spectest") {
        return Err(LINKED.into());
    }
    // The test host's functions do nothing.
    files.iter_mut().filter(|f| f.0 == "imports.blood").for_each(|f| f.1 = f.1.replace("  assert false\n", ""));

    let library = &files.iter().find(|f| f.0 == "lib.blood").unwrap().1;
    let exports = library.split("\npub fn memory_pages(").nth(1).unwrap();
    let names = exports.split("\npub fn ").skip(1).map(|text| text.split('(').next().unwrap().to_string());
    let exports = module.exports.iter().zip(names).map(|((export, func), name)| {
        let unsupported =
            report.unsupported.iter().find(|u| u.starts_with(&format!("function #{func}")) && !u[10 + func.to_string().len()..].starts_with(char::is_numeric));
        let target = match unsupported {
            Some(why) => Err(reason(why.split_once(": ").map_or(why, |w| w.1))),
            None => Ok((name, module.func_type(*func).result)),
        };
        (export.clone(), target)
    });
    let exports = exports.collect();
    Ok((Unit { file: file.into(), line, refuses: false, files, calls: vec![] }, exports))
}

/// Groups messages that differ only in names and numbers.
fn reason(message: &str) -> String {
    match message.split_once(" is not a function") {
        Some(_) => "imported memories, tables and globals".into(),
        None => message.lines().next().unwrap_or_default().chars().filter(|c| !c.is_ascii_digit()).collect(),
    }
}

fn argument(arg: &WastArg) -> Option<String> {
    let WastArg::Core(arg) = arg else { return None };
    Some(match arg {
        WastArgCore::I32(v) => format!(", {}u32.to_i32()", *v as u32),
        WastArgCore::I64(v) => format!(", {}u64.to_i64()", *v as u64),
        WastArgCore::F32(v) => format!(", std.f32.from_bits({}u32)", v.bits),
        WastArgCore::F64(v) => format!(", std.f64.from_bits({}u64)", v.bits),
        _ => return None,
    })
}

fn bits(ty: Option<Ty>, results: &[WastRet]) -> Option<Expect> {
    let (ty, result) = match (ty, results) {
        (None, []) => return Some(Expect::Bits(None)),
        (Some(ty), [WastRet::Core(result)]) => (ty, result),
        _ => return None,
    };
    let (mask, bits) = match (ty, result) {
        (Ty::I32, WastRetCore::I32(v)) => (u64::MAX, u64::from(*v as u32)),
        (Ty::I64, WastRetCore::I64(v)) => (u64::MAX, *v as u64),
        (Ty::F32, WastRetCore::F32(p)) => match p {
            NanPattern::Value(v) => (u64::MAX, u64::from(v.bits)),
            NanPattern::CanonicalNan => (0x7fff_ffff, 0x7fc0_0000),
            NanPattern::ArithmeticNan => (0x7fc0_0000, 0x7fc0_0000),
        },
        (Ty::F64, WastRetCore::F64(p)) => match p {
            NanPattern::Value(v) => (u64::MAX, v.bits),
            NanPattern::CanonicalNan => (u64::MAX >> 1, 0x7ff8 << 48),
            NanPattern::ArithmeticNan => (0x7ff8 << 48, 0x7ff8 << 48),
        },
        _ => return None,
    };
    Some(Expect::Bits(Some((mask, bits))))
}

// ---- building and running ----

fn batch(tools: &Tools, mode: &Mode, dir: &Path, units: &[Unit]) -> std::result::Result<Vec<(String, Outcome)>, String> {
    let program = match build(tools, dir, units) {
        Ok(program) => program,
        // One bad package must not hide the others.
        Err(_) if units.len() > 1 => {
            let (a, b) = units.split_at(units.len() / 2);
            let mut outcomes = batch(tools, mode, &dir.join("a"), a)?;
            outcomes.extend(batch(tools, mode, &dir.join("b"), b)?);
            return Ok(outcomes);
        }
        Err(e) => {
            let mut outcome = Outcome::default();
            let shown: String = e.to_string().lines().take(12).map(|l| format!("\n    {l}")).collect();
            outcome.failures.extend((0..units[0].calls.len().max(1)).map(|_| format!("{}:{}: does not build", units[0].file, units[0].line)));
            outcome.failures[0] += &shown;
            return Ok(vec![(units[0].file.clone(), outcome)]);
        }
    };
    units.iter().enumerate().map(|(i, unit)| Ok((unit.file.clone(), execute(mode, &program, i, unit).map_err(|e| e.to_string())?))).collect()
}

fn build(tools: &Tools, dir: &Path, units: &[Unit]) -> Result<PathBuf> {
    let app = dir.join("app");
    fs::create_dir_all(&app)?;
    let (mut members, mut deps, mut code, mut dispatch) = (String::new(), String::new(), String::new(), String::new());
    for (i, unit) in units.iter().enumerate() {
        let package = format!("m{i}");
        fs::create_dir_all(dir.join(&package))?;
        for (name, text) in &unit.files {
            fs::write(dir.join(&package).join(name), text.replace("PACKAGE", &package))?;
        }
        write!(members, "\"{package}\", ")?;
        write!(deps, "Dep {{ name: \"{package}\", source: .Path {{ path: \"../{package}\" }}, caps: [] }}, ")?;
        writeln!(dispatch, "  if unit == {i}u64 {{\n    let i: {package}.Instance = {package}.new()\n    out(0u64, 0u64)?")?;
        for (c, calls) in unit.calls.chunks(CHUNK).enumerate() {
            writeln!(dispatch, "    run_{i}_{c}(mut i, skip)?")?;
            writeln!(code, "priv fn run_{i}_{c}(mut i: {package}.Instance, skip: [u8]) needs {{ std.sys.Stdio }} fails {{ std.sys.IoError }} {{")?;
            for (k, call) in calls.iter().enumerate() {
                let id = c * CHUNK + k;
                let (text, n) = (call.code.replace("PACKAGE", &package), id + 1);
                let body = if call.answers { format!("out({n}u64, {text})?") } else { format!("{text}; out({n}u64, 0u64)?") };
                writeln!(code, "  if wanted(skip, {id}u64) {{ {body} }}")?;
            }
            code += "}\n";
        }
        dispatch += "  }\n";
    }
    fs::write(dir.join("workspace.blood"), format!("Workspace {{\n    members: [{members}\"app\"]\n}}\n"))?;
    fs::write(app.join("package.blood"), format!("Package {{\n    name: \"app\"\n    version: \"0.1.0\"\n    entry: \"app.main\"\n    deps: [{deps}]\n}}\n"))?;
    let main = format!(
        "namespace app

priv fn out(id: u64, bits: u64) needs {{ std.sys.Stdio }} fails {{ std.sys.IoError }} {{ std.sys.Stdio.write_out(\"${{id}} ${{bits}}\\n\")? }}
@overflow(wrap)
priv fn fnv(bytes: [u8]) -> u64 {{
  let h: u64 = 14695981039346656037u64
  for i in 0u64..bytes.len() {{ h = (h ^ bytes[i].to_u64()) * 1099511628211u64 }}
  h
}}
priv fn wanted(skip: [u8], id: u64) -> bool {{ id >= skip.len() || skip[id] == 48u8 }}

pub fn main() needs {{ std.sys.Stdio, std.sys.Env }} fails {{ std.sys.IoError, std.Malformed, std.Overflow }} {{
  let unit: u64 = std.num.parse_u64(std.sys.Env.arg(0u64).unwrap_or(\"0\"))?
  let skip: str = std.sys.Env.arg(1u64).unwrap_or(\"\")
{dispatch}}}
{code}"
    );
    fs::write(app.join("main.blood"), main)?;
    let output = tools.blood().current_dir(&app).args(["build", "app.main", "-o", "app"]).output()?;
    if !output.status.success() {
        return fail(format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr)));
    }
    Ok(app.join("app"))
}

type Answer = std::result::Result<u64, String>;

fn execute(mode: &Mode, program: &Path, index: usize, unit: &Unit) -> Result<Outcome> {
    let mut outcome = Outcome::default();
    // In normal mode, a write beyond the memory's size succeeds and would change what later commands see.
    let unchecked: Vec<bool> = unit.calls.iter().map(|c| !mode.strict && matches!(c.expect, Expect::OutOfBounds)).collect();
    let recursion: Vec<bool> = unit.calls.iter().map(|c| matches!(c.expect, Expect::Exhaustion)).collect();
    let later: Vec<bool> = unchecked.iter().zip(&recursion).map(|(a, b)| *a || *b).collect();
    let created = answers(program, index, &later, TIMEOUT)?;
    if unit.refuses || created.is_err() {
        let why = created.as_ref().err().map_or("no trap", |why| why);
        outcome.check(unit.refuses && created.is_err(), || format!("{}:{}: creating the instance: {why}", unit.file, unit.line));
        if created.is_err() {
            (0..unit.calls.len()).for_each(|_| outcome.failures.push(format!("{}:{}: no instance", unit.file, unit.line)));
        }
        return Ok(outcome);
    }
    let mut answers_by_call = created?;
    if unchecked.contains(&true) {
        let all = answers(program, index, &recursion, TIMEOUT)??;
        answers_by_call.iter_mut().zip(all).filter(|(a, _)| a.is_none()).for_each(|(a, now)| *a = now);
    }
    for at in (0..recursion.len()).filter(|&i| recursion[i]) {
        let others: Vec<bool> = (0..recursion.len()).map(|i| i != at).collect();
        answers_by_call[at] = answers(program, index, &others, RECURSION_TIMEOUT)??.swap_remove(at);
    }
    for (call, answer) in unit.calls.iter().zip(answers_by_call) {
        let answer = answer.ok_or("a command did not run")?;
        let ok = match (&call.expect, &answer) {
            (Expect::Anything, _) => {
                // Not an assertion, but it must not stop the program.
                if answer.is_ok() {
                    continue;
                }
                false
            }
            (Expect::Bits(None), Ok(_)) => true,
            (Expect::Bits(Some((mask, want))), Ok(got)) => {
                if !mode.strict && only_signaling(got & mask, *want) {
                    outcome.skip(SIGNALING);
                    continue;
                }
                got & mask == *want
            }
            (Expect::OutOfBounds, _) => {
                outcome.accesses += 1;
                outcome.stopped += usize::from(answer.is_err());
                if !mode.strict && answer.is_ok() {
                    outcome.skip(UNCHECKED);
                    continue;
                }
                answer.as_ref().is_err_and(|why| !why.starts_with("crash"))
            }
            (Expect::Trap, Err(why)) => !why.starts_with("crash"),
            (Expect::Exhaustion, Err(why)) if why != ENDLESS => true,
            (Expect::Exhaustion, _) => {
                outcome.skip(LOOPED);
                continue;
            }
            _ => false,
        };
        outcome.check(ok, || {
            let want = match call.expect {
                Expect::Bits(Some((_, want))) => format!("{want:#x}"),
                Expect::Bits(None) | Expect::Anything => "no trap".into(),
                Expect::Trap | Expect::OutOfBounds | Expect::Exhaustion => "a trap".into(),
            };
            let got = answer.map_or_else(|why| why, |bits| format!("{bits:#x}"));
            format!("{}:{}: {} gave {got}, expected {want}", unit.file, call.line, call.code.replace("PACKAGE.", ""))
        });
    }
    Ok(outcome)
}

/// What every command that is not left out answers, or why there is no instance.
fn answers(program: &Path, index: usize, left_out: &[bool], timeout: Duration) -> Result<std::result::Result<Vec<Option<Answer>>, String>> {
    let mut skip: Vec<u8> = left_out.iter().map(|&out| b'0' + u8::from(out)).collect();
    let mut answers: Vec<Option<Answer>> = left_out.iter().map(|_| None).collect();
    loop {
        let (text, stopped) = start(program, index, std::str::from_utf8(&skip)?, timeout)?;
        let mut lines = text.lines().filter_map(|l| l.split_once(' ')).filter_map(|(id, bits)| Some((id.parse::<usize>().ok()?, bits.parse::<u64>().ok()?)));
        if lines.next().is_none() {
            return Ok(Err(stopped.unwrap_or("no output".into())));
        }
        lines.for_each(|(id, bits)| answers[id - 1] = Some(Ok(bits)));
        let Some(why) = stopped else { return Ok(Ok(answers)) };
        let at = (0..skip.len()).find(|&i| skip[i] == b'0' && answers[i].is_none()).ok_or("stopped after the last command")?;
        (answers[at], skip[at]) = (Some(Err(why)), b'1');
    }
}

/// Whether the numbers differ only in the bit that makes a NaN a quiet one.
fn only_signaling(got: u64, want: u64) -> bool {
    [(0x7f80_0000, 1 << 22), (0x7ff << 52, 1 << 51)].iter().any(|&(exponent, quiet)| want & exponent == exponent && got ^ want == quiet)
}

/// What the program printed and, unless it ran to the end, why it stopped.
fn start(program: &Path, index: usize, skip: &str, timeout: Duration) -> Result<(String, Option<String>)> {
    let mut child = Command::new(program).args([&index.to_string(), skip]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let (mut out, mut err) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    let read = std::thread::spawn(move || {
        let mut text = String::new();
        out.read_to_string(&mut text).map(|_| text)
    });
    let errors = std::thread::spawn(move || {
        let mut text = vec![];
        err.read_to_end(&mut text).map(|_| String::from_utf8_lossy(&text).into_owned())
    });
    let since = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break Some(status);
        }
        if since.elapsed() > timeout {
            child.kill()?;
            child.wait()?;
            break None;
        }
        std::thread::sleep(Duration::from_millis(1));
    };
    let (text, errors) = (read.join().unwrap()?, errors.join().unwrap()?);
    let first = errors.lines().next().unwrap_or_default().to_string();
    let stopped = match status {
        Some(status) if status.success() => None,
        Some(status) if status.code() == Some(101) => Some(first.strip_prefix("blood trap: ").unwrap_or(&first).to_string()),
        Some(_) => Some(format!("crash: {first}")),
        None => Some(ENDLESS.into()),
    };
    Ok((text, stopped))
}
