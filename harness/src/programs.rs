//! Builds the benchmark programs: the same workloads through wasm2blood, through wasm2go, on other runtimes and in plain C.

use crate::{
    Result, fail,
    tools::{Tools, run},
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

pub struct Programs {
    pub dir: PathBuf,
}

/// Blood package name, fixture, extra converter arguments.
const PACKAGES: [(&str, &str, &[&str]); 13] = [
    ("hash_sha256", "hash_sha256", &[]),
    ("hash_md5", "hash_md5", &[]),
    ("hash_crc32", "hash_crc32", &[]),
    ("hash_blake3", "hash_blake3", &[]),
    ("zstd", "zstd", &[]),
    ("cjson", "cjson", &[]),
    ("cjson_fast", "cjson", &["--fast"]),
    ("cjson_own", "cjson", &["--keep-malloc"]),
    ("zstd_strict", "zstd", &["--strict"]),
    ("sqlite", "sqlite", &[]),
    ("cjson_strict", "cjson", &["--strict"]),
    ("heap_stress", "heap_stress", &[]),
    ("heap_stress_own", "heap_stress", &["--keep-malloc"]),
];

/// wasm2go's two kinds of output: engine name, converter arguments. By default it runs the Go compiler while
/// converting and ships what that produced as assembly; `-pure` leaves Go source.
pub const GO_MODES: [(&str, &[&str]); 2] = [("go", &["-pure"]), ("goasm", &[])];

/// Runtimes that have a program of their own in `programs/`, next to WAVM.
pub const RUNTIMES: [&str; 2] = ["wasmer", "wasmtime"];

const MODULES: [&str; 7] = ["hash_sha256", "hash_md5", "hash_crc32", "hash_blake3", "zstd", "cjson", "sqlite"];

impl Programs {
    pub fn new(tools: &Tools) -> Self {
        Programs { dir: tools.root.join("target/harness") }
    }

    pub fn build(tools: &Tools) -> Result<()> {
        let programs = Programs::new(tools);
        fs::create_dir_all(programs.dir.join("data"))?;
        programs.write_data(tools)?;
        std::thread::scope(|scope| -> Result<()> {
            let go = scope.spawn(|| programs.build_go(tools).map_err(|e| e.to_string()));
            let others = scope.spawn(|| programs.build_others(tools).map_err(|e| e.to_string()));
            programs.build_blood(tools)?;
            go.join().unwrap()?;
            Ok(others.join().unwrap()?)
        })
    }

    pub fn blood(&self) -> Command {
        self.command("blood/app/bench")
    }

    /// How to run one workload on every engine there is.
    pub fn engines(&self, tools: &Tools, workload: &str) -> Vec<(&'static str, Command)> {
        let mut engines = vec![("blood", self.blood()), ("go", self.command("go/bench")), ("goasm", self.command("goasm/bench"))];
        if tools.wavm().is_some() {
            engines.push(("wavm", self.command("wavm-bench")));
        }
        for name in RUNTIMES {
            if tools.runtime(name).is_some() {
                engines.push((name, self.command(&format!("{name}-bench"))));
            }
        }
        let native = match workload {
            // The original library, as built into this harness.
            "zstd" => self.command(std::env::current_exe().unwrap().to_str().unwrap()),
            "json" | "json_small" => self.command("native/json"),
            // Only the module is at hand, not the source it was made from.
            "sqlite" => return engines,
            hash => self.command(&format!("native/{hash}")),
        };
        engines.push(("native", native));
        engines
    }

    fn command(&self, path: &str) -> Command {
        let mut command = Command::new(self.dir.join(path));
        command.current_dir(&self.dir);
        command
    }

    fn build_blood(&self, tools: &Tools) -> Result<()> {
        let dir = self.dir.join("blood");
        let app = dir.join("app");
        fs::create_dir_all(&app)?;
        let (mut members, mut deps) = (String::new(), String::new());
        for (name, fixture, args) in PACKAGES {
            let imports = dir.join(name).join("imports.blood");
            if imports.exists() {
                fs::remove_file(&imports)?;
            }
            run(Command::new(tools.converter()).arg(tools.module(fixture)).arg("-o").arg(dir.join(name)).args(args))?;
            if name == "sqlite" {
                fs::write(&imports, sqlite_imports(&fs::read_to_string(&imports)?)?)?;
            }
            members += &format!("\"{name}\", ");
            deps += &format!("Dep {{ name: \"{name}\", source: .Path {{ path: \"../{name}\" }}, caps: [] }}, ");
        }
        fs::write(dir.join("workspace.blood"), format!("Workspace {{\n    members: [{members}\"app\"]\n}}\n"))?;
        let package = format!("Package {{\n    name: \"bench\"\n    version: \"0.1.0\"\n    entry: \"bench.main\"\n    deps: [{deps}]\n}}\n");
        fs::write(app.join("package.blood"), package)?;
        fs::write(app.join("main.blood"), blood_source())?;
        run(tools.blood().current_dir(&app).args(["build", "bench.main", "--symbols", "-o", "bench"]))
    }

    fn build_go(&self, tools: &Tools) -> Result<()> {
        for (mode, args) in GO_MODES {
            let dir = self.dir.join(mode);
            for name in MODULES {
                let package = dir.join(name);
                fs::create_dir_all(&package)?;
                run(&mut tools.wasm2go_command(args, name, &tools.module(name), &package))?;
            }
            fs::write(dir.join("go.mod"), "module bench\n\ngo 1.26\n")?;
            fs::write(dir.join("main.go"), include_str!("../programs/bench.go"))?;
            run(tools.go().current_dir(&dir).args(["build", "-o", "bench", "."]))?;
        }
        Ok(())
    }

    fn build_others(&self, tools: &Tools) -> Result<()> {
        self.build_wavm(tools)?;
        for name in RUNTIMES {
            if let Some(dir) = tools.runtime(name) {
                self.build_runtime(tools, name, &dir)?;
            }
        }
        self.build_native(tools)
    }

    /// The program that runs the workloads on a runtime, and the modules as that runtime's machine code.
    fn build_runtime(&self, tools: &Tools, name: &str, dir: &Path) -> Result<()> {
        let (bench, code) = (self.dir.join(format!("{name}-bench")), self.dir.join(name));
        fs::create_dir_all(&code)?;
        run(Command::new("clang++")
            .args(["-std=c++17", "-O2", "-I"])
            .arg(dir.join("include"))
            .arg(tools.root.join(format!("harness/programs/{name}.cpp")))
            .arg("-L")
            .arg(dir.join("lib"))
            .arg(format!("-l{name}"))
            .arg(format!("-Wl,-rpath,{}", dir.join("lib").display()))
            .arg("-o")
            .arg(&bench))?;
        for module in MODULES {
            let (from, to) = (tools.module(module), code.join(format!("{module}.bin")));
            run(&mut match name {
                // Its C library has no LLVM, but loads what LLVM made. The cache would go to the user's home directory.
                "wasmer" => {
                    let mut c = Command::new(dir.join("bin/wasmer"));
                    c.env("WASMER_DIR", self.dir.join("wasmer-home")).args(["compile", "--llvm"]).arg(from).arg("-o").arg(to);
                    c
                }
                _ => {
                    let mut c = Command::new(&bench);
                    c.arg("compile").arg(from).arg(to);
                    c
                }
            })?;
        }
        Ok(())
    }

    fn build_wavm(&self, tools: &Tools) -> Result<()> {
        let Some(wavm) = tools.wavm() else { return Ok(()) };
        fs::create_dir_all(self.dir.join("wavm"))?;
        for name in MODULES {
            run(Command::new(wavm.join("bin/wavm")).arg("compile").arg(tools.module(name)).arg(self.dir.join(format!("wavm/{name}.wasm"))))?;
        }
        run(Command::new("clang++")
            .args(["-std=c++17", "-O2", "-DWAVM_API=", "-DWAVM_PLATFORM_WINDOWS=0", "-DWAVM_PLATFORM_POSIX=1"])
            .arg("-I")
            .arg(wavm.join("include"))
            .arg("-I")
            .arg(wavm.join("include/WAVM/Inline/xxhash"))
            .arg(tools.root.join("harness/programs/wavm.cpp"))
            .arg("-L")
            .arg(wavm.join("lib"))
            .arg("-lWAVM")
            .arg(format!("-Wl,-rpath,{}", wavm.join("lib").display()))
            .arg("-o")
            .arg(self.dir.join("wavm-bench")))
    }

    fn build_native(&self, tools: &Tools) -> Result<()> {
        let dir = self.dir.join("native");
        fs::create_dir_all(&dir)?;
        let source = tools.root.join("harness/programs/native.c");
        let clang = |out: &str| {
            let mut command = Command::new("clang");
            command.args(["-O3", "-w", "-I"]).arg(tools.fixture("src")).arg(&source).arg("-o").arg(dir.join(out));
            command
        };
        for (name, init, last, size) in [("sha256", "256", "", 32), ("md5", "", "", 16), ("crc32", "-306674912", "", 4), ("blake3", "0", "32", 32)] {
            // Like the WebAssembly version, without the compiler's own memcpy: the source brings one.
            run(clang(name).arg("-fno-builtin").arg(format!("-DHASH=\"hash-wasm/{name}.c\"")).args([
                format!("-DINIT={init}"),
                format!("-DFINAL={last}"),
                format!("-DSIZE={size}"),
            ]))?;
        }
        run(clang("json").arg(tools.fixture("src/cJSON.c")).arg(tools.fixture("src/cjson_app.c")))
    }

    fn write_data(&self, tools: &Tools) -> Result<()> {
        let data = self.dir.join("data");
        let mut random = Random(0x9e3779b97f4a7c15);
        fs::write(data.join("queries.sql"), concat!(include_str!("../programs/queries.sql"), "\0"))?;
        fs::write(data.join("small.json"), records(&mut random, 4))?;
        fs::write(data.join("large.json"), records(&mut random, 24_000))?;
        let text = text(&mut random, &fs::read(tools.fixture("src/cJSON.c"))?, 32 << 20);
        fs::write(data.join("text.zst"), zstd::bulk::compress(&text, 3)?)?;
        Ok(())
    }
}

/// What SQLite needs besides WASI for a database in memory: no files, and a clock that stands still.
fn sqlite_imports(stubs: &str) -> Result<String> {
    let mut out = String::new();
    for stub in stubs.split_inclusive("\n}\n") {
        let answer = if stub.contains("___syscall_openat(") { "  -44i32\n}" } else { "  0i32\n}" };
        out += &stub.replace("  assert false\n", "").replace("  0i32\n}", answer);
    }
    if out.contains("-44i32") { Ok(out) } else { fail("unexpected imports of SQLite") }
}

/// Expands the templates in `bench.blood`: a block from `// KIND …` to `// END` is repeated for each package.
fn blood_source() -> String {
    let (mut out, mut dispatch) = (String::new(), String::new());
    let mut lines = include_str!("../programs/bench.blood").lines();
    while let Some(line) = lines.next() {
        let Some(kind) = ["HASH", "ZSTD", "CJSON", "HEAP"].into_iter().find(|k| line.starts_with(&format!("// {k} "))) else {
            out += line;
            out.push('\n');
            continue;
        };
        let block: String = lines.by_ref().take_while(|l| *l != "// END").map(|l| format!("{l}\n")).collect();
        match kind {
            "HASH" => {
                for (name, init, last, size) in
                    [("sha256", ", 256i32", "", 32), ("md5", "", "", 16), ("crc32", ", (-306674912i32)", "", 4), ("blake3", ", 0i32", ", 32i32", 32)]
                {
                    out += &block.replace("NAME", name).replace("INIT", init).replace("FINAL", last).replace("SIZE", &size.to_string());
                    dispatch += &format!("  if name == \"{name}\" {{ run_{name}(reps)? }}\n");
                }
            }
            "ZSTD" => ["zstd", "zstd_strict"].iter().for_each(|name| out += &block.replace("NAME", name)),
            "CJSON" => {
                for name in ["cjson", "cjson_fast", "cjson_own", "cjson_strict"] {
                    let fast = name == "cjson_fast";
                    let release = if fast { "cjson_fast.arena_reset(mut i, mark)".into() } else { format!("{name}.del(mut i, r)") };
                    out += &block.replace("NAME", name).replace("RELEASE", &release).replace("MARK", if fast { "cjson_fast.arena_mark(i)" } else { "0i32" });
                }
            }
            _ => {
                for (name, package) in [("heap", "heap_stress"), ("heap_own", "heap_stress_own")] {
                    out += &block.replace("run_NAME", &format!("run_{name}")).replace("NAME", package);
                }
            }
        }
    }
    out.replace("  // DISPATCH\n", &dispatch)
}

/// xorshift64*: the data must be the same on every machine.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545f4914f6cdd1d) >> 16
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn word(&mut self) -> String {
        (0..2 + self.below(8)).map(|_| b"etaoinshrdlucmfwypvbgkjqxz"[self.below(26).min(self.below(26))] as char).collect()
    }
}

fn records(random: &mut Random, count: usize) -> String {
    let mut out = String::from("[");
    for id in 0..count {
        let tags: Vec<String> = (0..random.below(5)).map(|_| format!("\"{}\"", random.word())).collect();
        let note: Vec<String> = (0..random.below(16)).map(|_| random.word()).collect();
        let (lat, lon) = (random.below(180_000_000) as f64 / 1e6 - 90.0, random.below(360_000_000) as f64 / 1e6 - 180.0);
        out += &format!(
            "{}{{\"id\":{id},\"name\":\"{} {}\",\"active\":{},\"score\":{},\"tags\":[{}],\"geo\":{{\"lat\":{lat},\"lng\":{lon}}},\"note\":\"line\\n\\\"{}\\\"\",\"none\":null}}",
            if id > 0 { "," } else { "" },
            random.word(),
            random.word(),
            random.below(2) == 0,
            random.below(2_000_000) as f64 / 1e3 - 1e3,
            tags.join(","),
            note.join(" ")
        );
    }
    out + "]"
}

/// Text that compresses about as well as source code: pieces of real code between new words and numbers.
fn text(random: &mut Random, code: &[u8], size: usize) -> Vec<u8> {
    let words: Vec<String> = (0..6000).map(|_| random.word()).collect();
    let mut out = Vec::with_capacity(size + 400);
    while out.len() < size {
        match random.below(10) {
            0..2 => {
                let (at, len) = (random.below(code.len() - 200), 12 + random.below(120));
                out.extend_from_slice(&code[at..at + len]);
            }
            2..4 if out.len() > 100_000 => {
                let (back, len) = (1 + random.below(90_000), 8 + random.below(60));
                let from = out.len() - back.max(len);
                out.extend_from_within(from..from + len);
            }
            4 => out.extend_from_slice(random.next().to_string().as_bytes()),
            _ => {
                let i = random.below(words.len()).min(random.below(words.len())).min(random.below(words.len()));
                out.extend_from_slice(words[i].as_bytes());
                out.push(b" \n_.(;,"[random.below(7).min(random.below(7))]);
            }
        }
    }
    out.truncate(size);
    out
}

/// The zstd workload on the original C library. Takes the same arguments as the other programs.
pub fn native_zstd(reps: u32) -> Result<()> {
    let src = fs::read("data/text.zst")?;
    let mut out = vec![0; 32 << 20];
    let (mut best, mut size) = (Duration::MAX, 0);
    for _ in 0..reps {
        let start = Instant::now();
        size = zstd::bulk::decompress_to_buffer(&src, &mut out)?;
        best = best.min(start.elapsed());
    }
    let check = out[..size].iter().fold(14695981039346656037u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(1099511628211));
    println!("{} {check} 0", best.as_nanos());
    Ok(())
}
