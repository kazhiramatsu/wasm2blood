//! Runs everything and collects raw numbers under stable names. What they mean is decided in `kpi.rs`.

use crate::{
    Result, converter, fail,
    process::{self, Usage},
    programs::{GO_MODES, Programs},
    read_results, spec,
    tools::{Tools, output},
};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub type Results = BTreeMap<String, f64>;

pub const WORKLOADS: [&str; 8] = ["sha256", "md5", "crc32", "blake3", "zstd", "json", "json_small", "sqlite"];
const VARIANTS: [&str; 6] = ["json.fast", "json_small.fast", "json.own", "json_small.own", "zstd.strict", "json.strict"];
const HEAPS: [&str; 6] = ["random", "random.own", "pinned", "pinned.own", "sizes", "sizes.own"];
/// Modules both converters can handle.
pub const CONVERTED: [&str; 3] = ["zstd", "cjson", "sqlite"];
/// Repetitions inside one process. The first run of one repetition is subtracted when counting instructions.
const REPEAT: u32 = 4;

/// Keeps the smallest value: noise only ever adds.
fn least(results: &mut Results, key: String, value: f64) {
    results.entry(key).and_modify(|v| *v = v.min(value)).or_insert(value);
}

/// Which processor this is, where Linux tells.
fn processor() -> Option<f64> {
    let info = fs::read_to_string("/proc/cpuinfo").ok()?;
    let part = info.lines().find_map(|l| l.strip_prefix("CPU part")?.trim_start().strip_prefix(": 0x"))?;
    u32::from_str_radix(part.trim(), 16).ok().map(f64::from)
}

pub fn all(tools: &Tools, rounds: u32) -> Result<Results> {
    let mut results = Results::new();
    results.extend(processor().map(|part| ("host.cpu".into(), part)));
    let programs = Programs::new(tools);
    // Done by child processes: on Linux, a process starts with the peak memory of the one that launched it, so this
    // one has to stay smaller than anything it measures.
    let this = std::env::current_exe()?;
    output(Command::new(&this).arg("build-programs"))?;
    for line in output(Command::new(&this).arg("converter-facts"))?.lines() {
        let (key, value) = line.split_once('\t').ok_or("converter-facts: unexpected output")?;
        results.insert(key.into(), value.parse()?);
    }
    // Failed tests are judged by the KPIs, so only their number matters here. Every commit gets other random modules.
    let seed = output(Command::new("git").args(["rev-parse", "--short=8", "HEAD"]).current_dir(&tools.root))?;
    let seed = u64::from_str_radix(seed.trim(), 16)?.to_string();
    for args in [&["spec"][..], &["fuzz", "--seed", &seed]] {
        eprintln!("== {}", args.join(" "));
        Command::new(&this).args(args).current_dir(&tools.root).stdout(std::io::stderr()).status()?;
        results.extend(read_results(&spec::results(tools, args[0]))?);
    }
    let go_cache = go_cache(tools, &programs)?;
    conversions(tools, &go_cache, rounds, &mut results)?;
    converter::measure(tools, rounds, &mut results)?;
    for round in 0..rounds {
        eprintln!("round {} of {rounds}", round + 1);
        let mut checks = BTreeMap::new();
        for workload in WORKLOADS {
            for (engine, command) in programs.engines(tools, workload) {
                run(engine, command, workload, &mut checks, &mut results)?;
            }
        }
        for variant in VARIANTS {
            run("blood", programs.blood(), variant, &mut checks, &mut results)?;
        }
    }
    heap(&programs, &mut results)?;
    whole_build(tools, &programs, &go_cache, &mut results)?;
    Ok(results)
}

/// Runs a workload and checks that every engine and variant computed the same answer.
fn run(engine: &str, mut command: Command, workload: &str, checks: &mut BTreeMap<String, String>, results: &mut Results) -> Result<()> {
    let program = command.get_program().to_owned();
    let dir = command.get_current_dir().unwrap().to_owned();
    let once = process::measure(Command::new(program).current_dir(dir).args([workload, "1"]))?;
    let many = process::measure(command.args([workload, &REPEAT.to_string()]))?;
    let (ns, check, _) = parse(&many)?;
    let base = workload.split('.').next().unwrap();
    let expected = checks.entry(base.into()).or_insert_with(|| check.clone());
    let wrong = f64::from(*expected != check || check == "0"); // Zero means that nothing was computed.
    *results.entry("mismatches".into()).or_default() += wrong;
    if wrong > 0.0 {
        eprintln!("MISMATCH {engine} {workload}: {check}, expected {expected}");
    }
    let key = |what: &str| format!("run.{engine}.{workload}.{what}");
    least(results, key("ms"), ns / 1e6);
    least(results, key("peak_mb"), many.peak_bytes / 1e6);
    if let (Some(many), Some(once)) = (many.instructions, once.instructions) {
        least(results, key("minstr"), (many - once) / f64::from(REPEAT - 1) / 1e6);
    }
    Ok(())
}

/// Time, answer and linear memory pages.
fn parse(usage: &Usage) -> Result<(f64, String, f64)> {
    let words: Vec<&str> = usage.stdout.split_whitespace().collect();
    match words[..] {
        [ns, check, pages] => Ok((ns.parse()?, check.into(), pages.parse()?)),
        _ => fail(format!("unexpected output {:?}", usage.stdout)),
    }
}

fn heap(programs: &Programs, results: &mut Results) -> Result<()> {
    for kind in HEAPS {
        let usage = process::measure(programs.blood().args([kind, "1"]))?;
        let (_, errors, pages) = parse(&usage)?;
        *results.entry("mismatches".into()).or_default() += f64::from(errors != "0");
        results.insert(format!("heap.{kind}.pages"), pages);
    }
    for workload in ["json", "json.own"] {
        for reps in ["2", "12"] {
            let (_, _, pages) = parse(&process::measure(programs.blood().args([workload, reps]))?)?;
            results.insert(format!("heap.{workload}.{reps}.pages"), pages);
        }
    }
    // Both numbers are high enough to rise above what the process itself needs at its start, which varies.
    let some = process::measure(programs.blood().args(["instances", "1024"]))?;
    let many = process::measure(programs.blood().args(["instances", "3072"]))?;
    results.insert("instance.kb".into(), (many.peak_bytes - some.peak_bytes) / 2048.0 / 1e3);
    results.insert("instance.us".into(), parse(&many)?.0 / 3072.0 / 1e3);
    Ok(())
}

/// Go's standard library ships as source; compile it first so that only the generated code is timed. Without `-pure`,
/// wasm2go compiles for both architectures on Linux, wherever it runs.
fn go_cache(tools: &Tools, programs: &Programs) -> Result<PathBuf> {
    let dir = programs.dir.join("whole");
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    let cache = dir.join("go-cache");
    fs::create_dir_all(&cache)?;
    output(tools.go().env("GOCACHE", &cache).args(["build", "std"]))?;
    for arch in ["amd64", "arm64"] {
        output(tools.go().env("GOCACHE", &cache).env("GOOS", "linux").env("GOARCH", arch).args(["build", "std"]))?;
    }
    Ok(cache)
}

fn conversions(tools: &Tools, go_cache: &Path, rounds: u32, results: &mut Results) -> Result<()> {
    let out = tools.root.join("target/harness/converted");
    fs::create_dir_all(&out)?;
    for name in CONVERTED.into_iter().chain(["esbuild"]) {
        let wasm = tools.module(name);
        for round in 0..rounds.max(3) {
            let mut commands = vec![("blood", Command::new(tools.converter()))];
            commands[0].1.arg(&wasm).arg("-o").arg(out.join(name)).arg("--allow-unsupported");
            // wasm2go v0.9.1 rejects this esbuild, and it is slow enough to need only one run.
            for (mode, args) in GO_MODES {
                if name != "esbuild" && (round == 0 || (mode == "go" && name != "sqlite")) {
                    let package = out.join(mode).join(name);
                    fs::create_dir_all(&package)?;
                    let mut go = tools.wasm2go_command(args, name, &wasm, &package);
                    go.env("GOCACHE", go_cache);
                    commands.push((mode, go));
                }
            }
            for (tool, mut command) in commands {
                let usage = process::measure(&mut command)?;
                let key = |what: &str| format!("convert.{tool}.{name}.{what}");
                least(results, key("ms"), usage.wall_ms);
                least(results, key("peak_mb"), usage.peak_bytes / 1e6);
                if let Some(count) = usage.instructions {
                    least(results, key("minstr"), count / 1e6);
                }
            }
        }
    }
    Ok(())
}

/// What the converter says about its own work. Prints `name<tab>value` lines.
pub fn converter_facts(tools: &Tools) -> Result<()> {
    let mut results = Results::new();
    for name in CONVERTED.into_iter().chain(["esbuild"]) {
        let wasm = tools.module(name);
        let bytes = fs::read(&wasm)?;
        let options = wasm2blood::Options {
            name: name.into(),
            allocator: Default::default(),
            family: None,
            threads: 1,
            allow_unsupported: true,
            state_machines: false,
            restructure: false,
            strict: false,
            low_memory_unused: 0,
        };
        let mut code = 0;
        let mut write = |file: &str, text: &str| {
            code += if file.starts_with("code_") { text.len() } else { 0 };
            Ok(())
        };
        let report = wasm2blood::translate(&bytes, &options, &mut write)?;
        let functions = report.functions as f64;
        results.insert(format!("convert.{name}.covered"), 100.0 * (1.0 - report.unsupported.len() as f64 / functions));
        results.insert(format!("convert.{name}.growth"), code as f64 / bytes.len() as f64);
        let out = tools.root.join("target/harness/converted").join(name);
        fs::create_dir_all(&out)?;
        let mut converter = Command::new(tools.converter());
        let text = output(converter.arg(&wasm).arg("-o").arg(&out).args(["--allow-unsupported", "--allocations", "-j", "1"]))?;
        let count: f64 = text.lines().find_map(|l| l.strip_prefix("allocations: ")).ok_or("the converter counted no allocations")?.parse()?;
        results.insert(format!("convert.{name}.allocations"), count / functions);
    }
    results.iter().for_each(|(k, v)| println!("{k}\t{v}"));
    Ok(())
}

/// From the wasm file to a finished program, with empty caches: what a user waits for the first time.
/// Converting alone would flatter wasm2blood, which leaves optimizing to the Blood compiler.
fn whole_build(tools: &Tools, programs: &Programs, go_cache: &Path, results: &mut Results) -> Result<()> {
    let name = "zstd";
    let dir = programs.dir.join("whole");
    let blood = dir.join("blood");
    fs::create_dir_all(blood.join("app"))?;
    fs::create_dir_all(dir.join("home"))?;
    fs::write(blood.join("workspace.blood"), format!("Workspace {{\n    members: [\"{name}\", \"app\"]\n}}\n"))?;
    let package = format!(
        "Package {{\n    name: \"app\"\n    version: \"0.1.0\"\n    entry: \"app.main\"\n    deps: [Dep {{ name: \"{name}\", source: .Path {{ path: \"../{name}\" }}, caps: [] }}]\n}}\n"
    );
    fs::write(blood.join("app/package.blood"), package)?;
    let body = "let i: zstd.Instance = zstd.new()\n  let a: i32 = zstd.malloc(mut i, 100i32)\n  std.sys.Stdio.write_out(\"${zstd.ZSTD_decompress(mut i, a, 50i32, a, 50i32)}\\n\")?";
    fs::write(
        blood.join("app/main.blood"),
        format!("namespace app\n\npub fn main() needs {{ std.sys.Stdio }} fails {{ std.sys.IoError }} {{\n  {body}\n}}\n"),
    )?;

    let wasm = tools.module(name);
    let mut convert = Command::new(tools.converter());
    convert.arg(&wasm).arg("-o").arg(blood.join(name));
    let mut build = tools.blood();
    build.env("HOME", dir.join("home")).current_dir(blood.join("app")).args(["build", "app.main", "-o", "app"]);
    steps("blood", name, [convert, build], results)?;

    let host = "type host struct{}\n\nfunc (host) Emscripten_notify_memory_growth(*zstd.Module, int32) {}\n";
    let main = format!(
        "package main\n\nimport \"bench/zstd\"\n\n{host}\nfunc main() {{\n\tm := zstd.New(host{{}})\n\ta := m.Malloc(100)\n\tprintln(m.ZSTDDecompress(a, 50, a, 50))\n}}\n"
    );
    for (mode, args) in GO_MODES {
        let go = dir.join(mode);
        fs::create_dir_all(go.join(name))?;
        fs::write(go.join("go.mod"), "module bench\n\ngo 1.26\n")?;
        fs::write(go.join("main.go"), &main)?;
        let mut convert = tools.wasm2go_command(args, name, &wasm, &go.join(name));
        convert.env("GOCACHE", go_cache);
        let mut build = tools.go();
        build.env("GOCACHE", go_cache).current_dir(&go).args(["build", "-o", "app", "."]);
        steps(mode, name, [convert, build], results)?;
    }
    Ok(())
}

fn steps(engine: &str, name: &str, commands: [Command; 2], results: &mut Results) -> Result<()> {
    let (mut ms, mut peak) = (0.0, 0f64);
    for mut command in commands {
        let usage = process::measure(&mut command)?;
        ms += usage.wall_ms;
        peak = peak.max(usage.peak_bytes);
    }
    results.insert(format!("whole.{engine}.{name}.ms"), ms);
    results.insert(format!("whole.{engine}.{name}.peak_mb"), peak / 1e6);
    Ok(())
}
