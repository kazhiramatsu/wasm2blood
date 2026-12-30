//! Builds the converter that is written in Blood and compares it with the one in Rust, which serves as the reference.

use crate::{
    Result, fail,
    measure::Results,
    process, spec,
    tools::{Tools, output},
};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
};
use wasmparser::{Parser, Payload, Validator, WasmFeatures};

/// Runtime files that the converter copies into its output. Blood cannot embed files, so they become constants.
const TEXTS: [&str; 6] = ["memory", "strict", "heap", "fast", "wasi", "callbacks"];

/// The source file with these constants.
fn texts(tools: &Tools) -> Result<String> {
    let mut out = String::from("namespace wasm2blood\n\n// Made from `runtime/*.blood` by `cargo harness converter`. Do not edit.\n");
    for name in TEXTS {
        let text = fs::read_to_string(tools.root.join(format!("runtime/{name}.blood")))?;
        if text.contains("\"##") {
            return fail(format!("runtime/{name}.blood contains the end of a raw string"));
        }
        out += &format!("\nconst {}: str = r##\"{text}\"##\n", name.to_uppercase());
    }
    Ok(out)
}

fn texts_path(tools: &Tools) -> PathBuf {
    tools.root.join("converter/runtime.blood")
}

/// Fails if the constants are not those of the runtime files.
pub fn check(tools: &Tools) -> Result<()> {
    if fs::read_to_string(texts_path(tools))? != texts(tools)? {
        return fail("converter/runtime.blood is outdated. Run `cargo harness converter`.");
    }
    Ok(())
}

/// Builds the converter, with the constants brought up to date first.
pub fn build(tools: &Tools) -> Result<()> {
    let text = texts(tools)?;
    if fs::read_to_string(texts_path(tools)).ok().as_ref() != Some(&text) {
        fs::write(texts_path(tools), text)?;
    }
    let program = tools.converter();
    fs::create_dir_all(program.parent().unwrap())?;
    output(tools.blood().current_dir(tools.root.join("converter")).args(["build", "--release", "-o"]).arg(program))?;
    Ok(())
}

/// How many damaged modules to try.
const DAMAGED: usize = 4000;

/// Ways to translate.
const MODES: [&[&str]; 6] = [
    &[],
    &["--strict", "--allow-unsupported"],
    &["--restructure", "--allow-unsupported"],
    &["--state-machines", "--keep-malloc", "--allow-unsupported"],
    &["--fast", "--allow-unsupported"],
    &["--low-memory-unused", "65536", "--allow-unsupported"],
];

/// What a converter did: its exit code, what it printed, and its files.
#[derive(PartialEq)]
struct Outcome {
    code: Option<i32>,
    text: String,
    files: BTreeMap<String, Vec<u8>>,
}

fn translate(program: &Path, args: &[&[&str]], wasm: &Path, out: &Path) -> Result<Outcome> {
    if out.exists() {
        fs::remove_dir_all(out)?;
    }
    let result = Command::new(program).arg(wasm).arg("-o").arg(out).args(["--name", "m"]).args(args.concat()).output()?;
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(out).into_iter().flatten() {
        let entry = entry?;
        files.insert(entry.file_name().to_string_lossy().into_owned(), fs::read(entry.path()).unwrap_or_default());
    }
    let text = [result.stdout, result.stderr].map(|t| String::from_utf8_lossy(&t).replace(&*out.to_string_lossy(), "OUT")).concat();
    Ok(Outcome { code: result.status.code(), text, files })
}

/// What is different, or nothing. The words for why a module is refused may differ, but both have to refuse it.
fn difference(rust: &Outcome, blood: &Outcome) -> Option<String> {
    if rust == blood || rust.code == Some(1) && blood.code == Some(1) && rust.files == blood.files {
        return None;
    }
    if rust.code != blood.code || rust.text != blood.text {
        return Some(format!("exit code {:?} and {:?}\n    Rust:  {}\n    Blood: {}", rust.code, blood.code, rust.text.trim(), blood.text.trim()));
    }
    let name = rust.files.keys().chain(blood.files.keys()).find(|k| rust.files.get(*k) != blood.files.get(*k))?;
    let [a, b] = [rust, blood].map(|o| String::from_utf8_lossy(o.files.get(name).map_or(&[], |t| t)).into_owned());
    let line = a.lines().zip(b.lines()).position(|(a, b)| a != b).unwrap_or(a.lines().count().min(b.lines().count()));
    let show = |t: &str| t.lines().nth(line).unwrap_or("(end)").chars().take(200).collect::<String>();
    Some(format!("{name}:{}\n    Rust:  {}\n    Blood: {}", line + 1, show(&a), show(&b)))
}

/// Whether the only difference is that Blood missed an error in code that uses a newer proposal. It does not know their
/// instructions and stops checking a function there, as such a function is never translated.
fn is_behind_foreign_code(wasm: &[u8], rust: &Outcome, blood: &Outcome) -> bool {
    if (rust.code, blood.code) != (Some(1), Some(0)) {
        return false;
    }
    let first_error = |features: WasmFeatures| {
        let mut validator = Validator::new_with_features(features);
        validator.validate_all(wasm).err().map(|e| (e.offset(), e.to_string()))
    };
    let known = first_error(WasmFeatures::WASM2.difference(WasmFeatures::SIMD));
    let all = first_error(WasmFeatures::all().difference(WasmFeatures::MEMORY64));
    // Something that needs a newer proposal comes first, or is itself what cannot be read.
    let error = known.as_ref().map(|e| e.0);
    matches!((known, all), (Some(known), Some(all)) if known.0 <= all.0 && known.1 != all.1) || error.is_some_and(|at| has_foreign_code(wasm, at))
}

/// Whether the function with an error at `error` has an instruction, there or before, of a proposal that neither converter
/// supports.
fn has_foreign_code(wasm: &[u8], error: u64) -> bool {
    for payload in Parser::new(0).parse_all(wasm) {
        let Ok(payload) = payload else { return false };
        let Payload::CodeSectionEntry(body) = payload else { continue };
        if !body.range().contains(&error) {
            continue;
        }
        let Ok(mut code) = body.get_operators_reader() else { return false };
        while !code.eof() && code.original_position() <= error {
            if matches!(wasm[code.original_position() as usize], 0x06..=0x0a | 0x12..=0x15 | 0x18 | 0x19 | 0x1f | 0xd3..=0xd6 | 0xfb | 0xfd | 0xfe) {
                return true;
            }
            if code.read().is_err() {
                return false;
            }
        }
    }
    false
}

/// Copies of small modules with a few bytes changed. Most are invalid, and both converters have to notice.
fn damaged(inputs: &[PathBuf], count: usize, dir: &Path) -> Result<Vec<PathBuf>> {
    let small: Vec<&PathBuf> = inputs.iter().filter(|p| fs::metadata(p).is_ok_and(|m| (20..100_000).contains(&m.len()))).collect();
    let mut state = 1u64;
    // Xorshift: any even spread will do, and the same modules every time make differences easy to repeat.
    let mut random = |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 16) as usize % below
    };
    let mut paths = vec![];
    for i in 0..if small.is_empty() { 0 } else { count } {
        let mut wasm = fs::read(small[random(small.len())])?;
        for _ in 0..=random(3) {
            let at = 8 + random(wasm.len() - 8);
            match random(6) {
                0 => drop(wasm.remove(at)),
                1 => wasm.insert(at, random(256) as u8),
                2 => wasm[at] ^= 1 << random(8),
                3 => wasm[at] = wasm[at].wrapping_add(1),
                4 => wasm[at] = 0xff,
                _ => wasm[at] = random(256) as u8,
            }
        }
        let path = dir.join(format!("damaged-{i}.wasm"));
        fs::write(&path, wasm)?;
        paths.push(path);
    }
    Ok(paths)
}

/// Translates every module there is with both converters, or only writes them to files. Returns the number of modules and the differences.
pub fn compare(tools: &Tools, only: &[String], extract: bool) -> Result<(usize, Vec<String>)> {
    let work = tools.root.join("target/harness/compare");
    let modules = work.join("modules");
    // The given files may be from an earlier run, so only a full run starts afresh.
    if only.is_empty() && modules.exists() {
        fs::remove_dir_all(&modules)?;
    }
    fs::create_dir_all(&modules)?;
    let mut inputs: Vec<PathBuf> = only.iter().map(PathBuf::from).collect();
    if only.is_empty() {
        inputs.extend(["esbuild", "sqlite"].map(|n| tools.sample(n)));
        inputs.extend(fs::read_dir(tools.root.join("tests/fixtures"))?.filter_map(|e| Some(e.ok()?.path())).filter(|p| p.extension() == Some("wasm".as_ref())));
        for dir in [spec::official(tools), spec::generated(tools)] {
            for (name, wasm) in spec::modules(&dir)? {
                let path = modules.join(format!("{name}.wasm"));
                fs::write(&path, wasm)?;
                inputs.push(path);
            }
        }
    }
    // The order decides which modules get damaged, and directories have none.
    inputs.sort();
    let intact = inputs.len();
    if only.is_empty() {
        inputs.extend(damaged(&inputs, DAMAGED, &modules)?);
    }
    if extract {
        return Ok((inputs.len(), vec![]));
    }
    let (next, found) = (AtomicUsize::new(0), Mutex::new(vec![]));
    let worker = |id: usize| -> Result<()> {
        let out = work.join(id.to_string());
        loop {
            let index = next.fetch_add(1, Relaxed);
            let Some(wasm) = inputs.get(index) else { return Ok(()) };
            // Of damaged modules there are many, and most are refused before the mode matters.
            let modes = if index < intact { &MODES[..] } else { &MODES[1..2] };
            for (i, mode) in modes.iter().enumerate() {
                let rust = translate(&tools.wasm2blood(), &[mode], wasm, &out)?;
                // How the work is shared must not show in the output.
                let threads: &[&str] = if i == 0 && index < intact { &["1", "3"] } else { &["2"] };
                for threads in threads {
                    let blood = translate(&tools.converter(), &[mode, &["-j", threads]], wasm, &out)?;
                    if let Some(what) = difference(&rust, &blood)
                        && !is_behind_foreign_code(&fs::read(wasm)?, &rust, &blood)
                    {
                        let name = wasm.file_name().unwrap_or_default().to_string_lossy();
                        found.lock().unwrap().push(format!("{name} {} (-j {threads}): {what}", mode.join(" ")));
                    }
                }
            }
        }
    };
    std::thread::scope(|scope| -> Result<()> {
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
        let workers: Vec<_> = (0..threads).map(|id| scope.spawn(move || worker(id).map_err(|e| e.to_string()))).collect();
        workers.into_iter().try_for_each(|w| Ok(w.join().unwrap()?))
    })?;
    let mut found = found.into_inner().unwrap();
    found.sort();
    Ok((inputs.len(), found))
}

/// Numbers of threads to measure with.
pub const THREADS: [&str; 3] = ["1", "2", "4"];
pub const MEASURED: [&str; 2] = ["sqlite", "esbuild"];

/// Times both converters.
pub fn measure(tools: &Tools, rounds: u32, results: &mut Results) -> Result<()> {
    let out = tools.root.join("target/harness/converted");
    fs::create_dir_all(&out)?;
    let engines = [("blood", tools.converter()), ("rust", tools.wasm2blood())];
    for _ in 0..rounds.max(3) * 3 {
        for name in MEASURED {
            for threads in THREADS {
                for (engine, program) in &engines {
                    let mut command = Command::new(program);
                    command.arg(tools.module(name)).arg("-o").arg(out.join(format!("{name}-{engine}"))).args(["--name", name]);
                    let usage = process::measure(command.args(["--allow-unsupported", "-j", threads]))?;
                    let mut least = |what: &str, value: f64| {
                        results.entry(format!("self.{engine}.{name}.{threads}.{what}")).and_modify(|v| *v = v.min(value)).or_insert(value);
                    };
                    least("ms", usage.wall_ms);
                    least("peak_mb", usage.peak_bytes / 1e6);
                    usage.instructions.inspect(|n| least("minstr", n / 1e6));
                }
            }
        }
    }
    let size = |path: PathBuf| fs::metadata(path).map(|m| m.len() as f64 / 1e6);
    results.insert("self.rust.program_mb".into(), size(tools.wasm2blood())?);
    results.insert("self.blood.program_mb".into(), size(tools.converter())?);
    Ok(())
}
