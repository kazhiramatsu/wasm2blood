//! Translates real C libraries, builds them with Blood as a dependency of a small program, and compares the
//! program's output with values computed by independent implementations (see `fixtures/README.md`).
//!
//! Needs Blood 0.0.27: on `PATH`, or named by the `BLOOD` environment variable.

use std::{
    fs,
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
};

struct Library {
    fixture: &'static str,
    args: &'static [&'static str],
}

const fn library(fixture: &'static str) -> Library {
    Library { fixture, args: &[] }
}

fn output(command: &mut Command) -> String {
    let shown = format!("{command:?}");
    let result = command.output().unwrap_or_else(|e| panic!("{shown}: {e}\nInstall Blood 0.0.27 or set BLOOD to its path."));
    let text = String::from_utf8_lossy(&result.stdout).into_owned();
    assert!(result.status.success(), "{shown} failed\n{text}{}", String::from_utf8_lossy(&result.stderr));
    text
}

/// Runs `body` as the main function of a program that depends on every library, each named after its fixture.
fn run(test: &str, libraries: &[Library], body: &str) -> String {
    output(&mut Command::new(build(test, libraries, body)))
}

fn build(test: &str, libraries: &[Library], body: &str) -> PathBuf {
    build_with(test, libraries, "", body, "")
}

/// Turns a fixture that is written as text into a module.
fn assemble(name: &str) {
    let text = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name).with_extension("wat");
    fs::write(Path::new(env!("CARGO_TARGET_TMPDIR")).join(name).with_extension("wasm"), wat::parse_file(text).unwrap()).unwrap();
}

/// The same with more definitions, and more services for the main function.
fn build_with(test: &str, libraries: &[Library], definitions: &str, body: &str, needs: &str) -> PathBuf {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&dir);
    let app = dir.join("app");
    fs::create_dir_all(&app).unwrap();
    let (mut members, mut deps) = (String::new(), String::new());
    for library in libraries {
        let name = library.fixture;
        // Modules that a test makes itself are in the temporary directory.
        let made = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name).with_extension("wasm");
        let wasm = if made.exists() { made } else { fixtures.join(name).with_extension("wasm") };
        output(Command::new(env!("CARGO_BIN_EXE_wasm2blood")).arg(wasm).arg("-o").arg(dir.join(name)).args(library.args));
        members += &format!("\"{name}\", ");
        deps += &format!("Dep {{ name: \"{name}\", source: .Path {{ path: \"../{name}\" }}, caps: [] }}, ");
    }
    fs::write(dir.join("workspace.blood"), format!("Workspace {{\n    members: [{members}\"app\"]\n}}\n")).unwrap();
    fs::write(app.join("package.blood"), format!("Package {{\n    name: \"app\"\n    version: \"0.1.0\"\n    entry: \"app.main\"\n    deps: [{deps}]\n}}\n"))
        .unwrap();
    let helpers = "
priv fn hex(bytes: [u8]) -> u64 {
  let h: u64 = 0u64
  for i in 0u64..8u64 { if i < bytes.len() { h = h << 8u64 | bytes[i].to_u64() } }
  h
}
@overflow(wrap)
priv fn fnv(bytes: [u8]) -> u64 {
  let h: u64 = 14695981039346656037u64
  for i in 0u64..bytes.len() { h = (h ^ bytes[i].to_u64()) * 1099511628211u64 }
  h
}
priv fn pattern() -> Vec<u8> {
  let v: Vec<u8> = std.Vec.zeroed_u8(16384u64)
  for i in 0u64..16384u64 { v[i] = ((i * 7u64 + 3u64) & 255u64).to_u8() }
  v
}
";
    let main =
        format!("namespace app\n{helpers}{definitions}\npub fn main() needs {{ std.sys.Stdio, std.sys.Fs{needs} }} fails {{ std.sys.IoError }} {{\n{body}}}\n");
    fs::write(app.join("main.blood"), main.replace("FIXTURES", fixtures.to_str().unwrap())).unwrap();
    let blood = std::env::var("BLOOD").unwrap_or("blood".into());
    output(Command::new(blood).current_dir(&app).args(["build", "app.main", "-o", "app"]));
    app.join("app")
}

/// Hashes "abc", then 128 KiB of a pattern in 16 KiB updates. Prints the first eight digest bytes of each.
fn hash(name: &str, init: &str, last: &str) -> String {
    format!(
        "
  let i: hash_{name}.Instance = hash_{name}.new()
  let p: i32 = hash_{name}.Hash_GetBuffer(mut i)
  hash_{name}.Hash_Init(mut i{init})
  hash_{name}.write_bytes(mut i, p, b\"abc\")
  hash_{name}.Hash_Update(mut i, 3i32)
  hash_{name}.Hash_Final(mut i{last})
  let small: u64 = hex(hash_{name}.read_bytes(i, p, 8i32))
  hash_{name}.Hash_Init(mut i{init})
  for _k in 0u64..8u64 {{
    hash_{name}.write_bytes(mut i, p, pattern())
    hash_{name}.Hash_Update(mut i, 16384i32)
  }}
  hash_{name}.Hash_Final(mut i{last})
  std.sys.Stdio.write_out(\"${{small}} ${{hex(hash_{name}.read_bytes(i, p, 8i32))}}\\n\")?
"
    )
}

fn expect_hash(name: &'static str, fixture: &'static str, init: &str, last: &str, small: u64, large: u64) {
    assert_eq!(run(fixture, &[library(fixture)], &hash(name, init, last)), format!("{small} {large}\n"));
}

#[test]
fn sha256() {
    expect_hash("sha256", "hash_sha256", ", 256i32", "", 0xba7816bf8f01cfea, 0x9da12ab2cd07bf79);
}

#[test]
fn md5() {
    expect_hash("md5", "hash_md5", "", "", 0x900150983cd24fb0, 0x32bf21a5ac18f917);
}

#[test]
fn blake3() {
    expect_hash("blake3", "hash_blake3", ", 0i32", ", 32i32", 0x6437b3ac38465133, 0x3be81e118bfa0b3a);
}

#[test]
fn crc32() {
    // The digest has four bytes; the rest of the buffer still holds input.
    let body = hash("crc32", ", (-306674912i32)", "").replace("p, 8i32)", "p, 4i32)");
    assert_eq!(run("hash_crc32", &[library("hash_crc32")], &body), format!("{} {}\n", 0x352441c2, 0x25f70869));
}

#[test]
fn xxhash64() {
    // The seed is read from the buffer.
    let body = hash("xxhash64", "", "").replace(
        "  hash_xxhash64.Hash_Init",
        "  hash_xxhash64.write_bytes(mut i, p, b\"\\x00\\x00\\x00\\x00\\x00\\x00\\x00\\x00\")\n  hash_xxhash64.Hash_Init",
    );
    assert_eq!(run("hash_xxhash64", &[library("hash_xxhash64")], &body), format!("{} {}\n", 0x44bc2cf5ad770999u64, 0x92613613fc489f44u64));
}

fn zstd(test: &str, args: &'static [&'static str]) {
    let text = run(
        test,
        &[Library { fixture: "zstd", args }],
        "
  let src: Vec<u8> = std.sys.Fs.read(\"FIXTURES/words.zst\")?
  let i: zstd.Instance = zstd.new()
  for _k in 0u64..3u64 {
    let a: i32 = zstd.malloc(mut i, src.len().to_i32())
    zstd.write_bytes(mut i, a, src)
    let b: i32 = zstd.malloc(mut i, 400000i32)
    let n: i32 = zstd.ZSTD_decompress(mut i, b, 400000i32, a, src.len().to_i32())
    std.sys.Stdio.write_out(\"${n} ${fnv(zstd.read_bytes(i, b, n))}\\n\")?
    zstd.free(mut i, b)
    zstd.free(mut i, a)
  }
",
    );
    assert_eq!(text, "394954 12829312558434908914\n".repeat(3));
}

#[test]
fn zstd_decompresses() {
    zstd("zstd", &[]);
}

#[test]
fn zstd_strict() {
    zstd("zstd_strict", &["--strict"]);
}

/// Its data and its stack are above the first 1024 bytes, as in all modules that Emscripten builds.
#[test]
fn zstd_with_low_memory_unused() {
    zstd("zstd_low", &["--low-memory-unused", "1024"]);
}

/// Built from the control flow alone, which real code only needs when it nests very deeply.
#[test]
fn zstd_restructured() {
    zstd("zstd_restructured", &["--restructure"]);
}

/// Every statement that can be cut into states is, which real code only needs when it nests very deeply.
#[test]
fn zstd_as_state_machines() {
    zstd("zstd_flat", &["--state-machines"]);
}

/// The module starts with 16 MiB, so a 20 MB buffer makes it grow and call `emscripten_notify_memory_growth`.
#[test]
fn zstd_works_after_memory_grows() {
    let text = run(
        "zstd_grow",
        &[library("zstd")],
        "
  let src: Vec<u8> = std.sys.Fs.read(\"FIXTURES/words.zst\")?
  let i: zstd.Instance = zstd.new()
  let before: i32 = zstd.memory_pages(i)
  let a: i32 = zstd.malloc(mut i, src.len().to_i32())
  zstd.write_bytes(mut i, a, src)
  let b: i32 = zstd.malloc(mut i, 20000000i32)
  let n: i32 = zstd.ZSTD_decompress(mut i, b, 20000000i32, a, src.len().to_i32())
  std.sys.Stdio.write_out(\"${n} ${fnv(zstd.read_bytes(i, b, n))} ${zstd.memory_pages(i) > before}\")?
",
    );
    assert_eq!(text, "394954 12829312558434908914 true");
}

/// Parses a document, walks it, prints it back and frees it, `rounds` times. Returns the results and the memory size.
fn cjson(test: &str, args: &'static [&'static str], rounds: u32, before: &str, after: &str) -> (String, u32) {
    let body = "
  provide { cjson.Wasi.Nothing } {
  let src: Vec<u8> = std.sys.Fs.read(\"FIXTURES/records.json\")?
  let i: cjson.Instance = cjson.new()
  let s: i32 = cjson.buf_(mut i, src.len().to_i32())
  cjson.write_bytes(mut i, s, src)
  let sum: u32 = 0u32
  let printed: u32 = 0u32
  BEFORE
  for _k in 0u64..ROUNDSu64 {
    let r: i32 = cjson.parse(mut i, s, src.len().to_i32())
    sum = cjson.sum(mut i, r).to_u32()
    printed = cjson.print(mut i, r).to_u32()
    cjson.del(mut i, r)
    AFTER
  }
  std.sys.Stdio.write_out(\"${sum} ${printed} ${cjson.memory_pages(i)}\")?
  }
";
    let body = body.replace("BEFORE", before).replace("AFTER", after).replace("ROUNDS", &rounds.to_string());
    let text = run(test, &[Library { fixture: "cjson", args }], &body);
    let (result, pages) = text.rsplit_once(' ').unwrap();
    (result.to_string(), pages.parse().unwrap())
}

const CJSON: &str = "1805876950 1961072208";

#[test]
fn cjson_with_the_reclaiming_arena() {
    let (result, few) = cjson("cjson_auto_5", &[], 5, "", "");
    assert_eq!(result, CJSON);
    let (result, many) = cjson("cjson_auto_300", &[], 300, "", "");
    assert_eq!(result, CJSON);
    assert_eq!(few, many, "memory grows with every round");
}

#[test]
fn cjson_with_low_memory_unused() {
    assert_eq!(cjson("cjson_low", &["--low-memory-unused", "1024"], 5, "", "").0, CJSON);
}

#[test]
fn cjson_strict() {
    assert_eq!(cjson("cjson_strict", &["--strict"], 5, "", "").0, CJSON);
}

#[test]
fn cjson_with_its_own_malloc() {
    assert_eq!(cjson("cjson_original", &["--keep-malloc"], 5, "", "").0, CJSON);
}

#[test]
fn cjson_fast_needs_resets() {
    let (result, pages) = cjson("cjson_fast", &["--fast"], 300, "let mark: i32 = cjson.arena_mark(i)", "cjson.arena_reset(mut i, mark)");
    assert_eq!(result, CJSON);
    assert!(pages < 40, "a reset does not give memory back: {pages} pages");
    let (result, pages) = cjson("cjson_fast_no_reset", &["--fast"], 40, "", "");
    assert_eq!(result, CJSON);
    assert!(pages > 200, "free should do nothing with --fast: {pages} pages");
}

#[test]
fn heap_keeps_contents_and_reuses_memory() {
    let text = run(
        "heap",
        &[library("heap_stress")],
        "
  let i: heap_stress.Instance = heap_stress.new()
  let a: i32 = heap_stress.stress(mut i, 400000i32, 1i32)
  std.sys.Stdio.write_out(\"random ${a} ${heap_stress.memory_pages(i)}\\n\")?
  let j: heap_stress.Instance = heap_stress.new()
  let b: i32 = heap_stress.pin(mut j)
  std.sys.Stdio.write_out(\"pinned ${b} ${heap_stress.memory_pages(j)}\\n\")?
  let k: heap_stress.Instance = heap_stress.new()
  let c: i32 = heap_stress.phase(mut k)
  std.sys.Stdio.write_out(\"sizes ${c} ${heap_stress.memory_pages(k)}\\n\")?
  let l: heap_stress.Instance = heap_stress.new()
  let d: i32 = heap_stress.grow_buffers(mut l, 5i32)
  let early: i32 = heap_stress.memory_pages(l)
  let e: i32 = heap_stress.grow_buffers(mut l, 300i32)
  std.sys.Stdio.write_out(\"growing ${d + e} ${heap_stress.memory_pages(l)} ${early}\\n\")?
",
    );
    // Errors found by the program itself, then a page limit: a leak would need thousands.
    for (line, (name, limit)) in text.lines().zip([("random", 600), ("pinned", 350), ("sizes", 520), ("growing", 300)]) {
        let words: Vec<&str> = line.split(' ').collect();
        assert_eq!(words[..2], [name, "0"], "{text}");
        assert!(words[2].parse::<u32>().unwrap() < limit, "{text}");
    }
    assert_eq!(text.lines().count(), 4);
}

/// Far deeper than Blood accepts: `if`s, blocks and loops around each other, with jumps that leave many at once.
mod deep_nesting {
    const DEPTH: u32 = 400;

    /// `r` collects the path taken, `c` counts loop ends.
    pub fn wat(d: u32) -> String {
        if d == DEPTH {
            return "(local.set $r (i32.add (local.get $r) (i32.const 1)))".into();
        }
        let inner = wat(d + 1);
        let mark = format!("(local.set $r (i32.add (i32.mul (local.get $r) (i32.const 31)) (i32.const {d})))");
        match d % 40 {
            7 => format!(
                "(loop $l{d} {inner} (local.set $c (i32.add (local.get $c) (i32.const 1))) (br_if $l{d} (i32.and (i32.lt_u (local.get $c) (i32.const 40)) (i32.eqz (i32.rem_u (local.get $c) (i32.const 3)))))) {mark}"
            ),
            13 | 26 => format!(
                "(block $b{d} (br_if $b{d} (i32.eq (local.get $k) (i32.const {d}))) {inner} {mark} (br_if $b{} (i32.eq (local.get $k) (i32.const {}))) {mark}) {mark}",
                if d > 150 { d / 40 * 40 - 120 + 13 } else { d },
                1000 + d
            ),
            _ if d % 2 == 0 => format!("(if (i32.gt_u (local.get $n) (i32.const {d})) (then {inner} {mark}) (else {mark} {mark}))"),
            _ => format!("(if (i32.gt_u (local.get $n) (i32.const {d})) (then {mark} {inner}))"),
        }
    }

    /// The same program in Rust. Returns the label a jump is on its way to.
    pub fn run(d: u32, n: u32, k: u32, r: &mut i32, c: &mut u32) -> Option<u32> {
        let mark = |r: &mut i32| *r = r.wrapping_mul(31).wrapping_add(d as i32);
        if d == DEPTH {
            *r = r.wrapping_add(1);
            return None;
        }
        match d % 40 {
            7 => loop {
                if let Some(to) = run(d + 1, n, k, r, c) {
                    return Some(to);
                }
                *c += 1;
                if *c >= 40 || !c.is_multiple_of(3) {
                    break;
                }
            },
            13 | 26 => {
                let mut body = || {
                    if k == d {
                        return Some(d);
                    }
                    if let Some(to) = run(d + 1, n, k, r, c) {
                        return Some(to);
                    }
                    mark(r);
                    if k == 1000 + d {
                        return Some(if d > 150 { d / 40 * 40 - 120 + 13 } else { d });
                    }
                    mark(r);
                    None
                };
                if let Some(to) = body()
                    && to != d
                {
                    return Some(to);
                }
            }
            _ if d % 2 == 0 => {
                if n > d {
                    if let Some(to) = run(d + 1, n, k, r, c) {
                        return Some(to);
                    }
                } else {
                    mark(r);
                }
            }
            _ => {
                if n > d {
                    mark(r);
                    return run(d + 1, n, k, r, c);
                }
                return None;
            }
        }
        mark(r);
        None
    }
}

#[test]
fn very_deep_nesting_becomes_a_state_machine() {
    let wat = format!(
        r#"(module (func (export "f") (param $n i32) (param $k i32) (result i32) (local $r i32) (local $c i32) {} (local.get $r)))"#,
        deep_nesting::wat(0)
    );
    fs::write(Path::new(env!("CARGO_TARGET_TMPDIR")).join("deep_nesting.wasm"), wat::parse_str(wat).unwrap()).unwrap();
    let (mut body, mut want) = (String::from("  let i: deep_nesting.Instance = deep_nesting.new()\n"), String::new());
    for n in [0, 1, 6, 8, 14, 33, 150, 399, 1000] {
        for k in [0, 13, 26, 53, 213, 346, 1013, 1173, 1253, 1386] {
            body += &format!("  std.sys.Stdio.write_out(\"${{deep_nesting.f(mut i, {n}i32, {k}i32)}}\\n\")?\n");
            let (mut r, mut c) = (0, 0);
            assert_eq!(deep_nesting::run(0, n, k, &mut r, &mut c), None);
            want += &format!("{r}\n");
        }
    }
    assert_eq!(run("deep", &[library("deep_nesting")], &body), want);
}

/// Offsets of up to 23 bits are covered by the unused space behind the memory, larger ones are added to the address.
#[test]
fn constant_offsets_reach_the_right_bytes() {
    const OFFSETS: [u32; 7] = [0, 65535, 65536, 8_388_600, 8_388_607, 8_388_608, 12_000_000];
    let mut functions = String::new();
    for offset in OFFSETS {
        functions += &format!(
            r#"(func (export "w{offset}") (param i32 i64) (i64.store offset={offset} (local.get 0) (local.get 1)))
               (func (export "b{offset}") (param i32 i32) (i32.store8 offset={offset} (local.get 0) (local.get 1)))
               (func (export "r{offset}") (param i32) (result i64) (i64.load offset={offset} (local.get 0)))
               (func (export "h{offset}") (param i32) (result i32) (i32.load16_s offset={offset} (local.get 0)))"#
        );
    }
    let wat = format!("(module (memory (export \"memory\") 200) {functions})");
    fs::write(Path::new(env!("CARGO_TARGET_TMPDIR")).join("offsets.wasm"), wat::parse_str(wat).unwrap()).unwrap();
    let (mut body, mut want) = (String::from("  let i: offsets.Instance = offsets.new()\n"), String::new());
    let mut print = |body: &mut String, call: String, value: i64| {
        *body += &format!("  std.sys.Stdio.write_out(\"${{{call}}}\\n\")?\n");
        want += &format!("{value}\n");
    };
    // Written through the offset and read by address, and the other way round.
    for (k, offset) in OFFSETS.into_iter().enumerate() {
        let (base, value) = (1_000 + k as u32 * 16, 0x1122_3344_5566_7780 + k as i64);
        body += &format!("  offsets.w{offset}(mut i, {base}i32, {value}i64)\n");
        print(&mut body, format!("offsets.r0(mut i, {}i32)", base + offset), value);
        body += &format!("  offsets.b0(mut i, {}i32, 255i32)\n", base + offset + 1);
        print(&mut body, format!("offsets.r{offset}(mut i, {base}i32)"), value | 0xff00);
        print(&mut body, format!("offsets.h{offset}(mut i, {base}i32)"), (0xff80 + k as i64) as i16 as i64);
    }
    // An address past 4 GiB must not wrap around to the start of the memory.
    body += "  std.sys.Stdio.write_out(\"${offsets.r12000000(mut i, -16i32)}\\n\")?\n";
    let result = Command::new(build("offsets", &[library("offsets")], &body)).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&result.stdout), want);
    assert!(!result.status.success());
}

#[test]
fn wasi_goes_through_the_service() {
    assemble("wasi");
    // Twice the same, first with nothing at all, then with what this process has.
    let calls = |name: &str| {
        format!(
            r#"
    let i: wasi.Instance = wasi.new()
    std.sys.Stdio.write_out("{name}: ${{wasi.pure(mut i, 14i32)}} ${{wasi.hello(mut i)}}\n")?
    std.sys.Stdio.write_out("args ${{wasi.args(mut i)}} env ${{wasi.env(mut i) > 0i32}} status ${{wasi.status(mut i)}}\n")?
    std.sys.Stdio.write_out("files ${{wasi.directories(mut i)}} bad ${{wasi.bad(mut i)}} ${{wasi.bad_out(mut i)}}\n")?
    let year: i64 = 31556952000000000i64
    std.sys.Stdio.write_out("wall ${{wasi.time(mut i, 0i32) > 50i64 * year}} steady ${{wasi.time(mut i, 1i32) > 0i64}}\n")?
    std.sys.Stdio.write_out("dice ${{wasi.dice(mut i) != wasi.dice(mut i)}}\n")?
    let before: i64 = wasi.time(mut i, 1i32)
    let events: i32 = wasi.sleep(mut i, 20000000i64)
    std.sys.Stdio.write_out("events $events slept ${{wasi.time(mut i, 1i32) - before >= 20000000i64}}\n")?
    std.sys.Stdio.write_out("read ${{wasi.cat(mut i)}}\n")?
    wasi.end(mut i, 1i32, 5i32)
"#
        )
    };
    let end = "    wasi.end(mut i, 0i32, 7i32)\n    std.sys.Stdio.write_out(\"not reached\")?\n";
    let body = format!("  provide {{ wasi.Wasi.Nothing }} {{{}  }}\n  provide {{ wasi.Wasi.Process }} {{{}{end}  }}\n", calls("nothing"), calls("process"));
    let program = build_with("wasi", &[library("wasi")], "", &body, ", std.sys.Clock, std.sys.Env, std.sys.Process, std.sys.Random");
    let input = Path::new(env!("CARGO_TARGET_TMPDIR")).join("wasi.txt");
    fs::write(&input, "one\ntwo, which does not fit into the first of the two buffers that `cat` has\n").unwrap();
    let result = Command::new(&program).arg0("name").args(["first", "2"]).stdin(fs::File::open(input).unwrap()).output().unwrap();
    let expected = "\
nothing: 42 12
args 0 env false status 8
files 8 bad 21 21
wall false steady false
dice true
events 1 slept false
read 0
hello, wasi
process: 42 12
args 3013 env true status 8
files 8 bad 21 21
wall true steady true
dice true
events 1 slept true
one
two, which does not fit into the first of the two buffers that `cat` has
read 77
";
    assert_eq!((String::from_utf8_lossy(&result.stdout).as_ref(), result.status.code()), (expected, Some(7)));
}

#[test]
fn callbacks_go_to_the_host() {
    assemble("callbacks");
    let objects = r#"
layer Objects: callbacks.Callbacks {
  fn invoke(object: i32, method: i32, request: [u8]) -> Vec<u8> {
    let answer: Vec<u8> = request.to_vec()
    for _i in 0i32..object * 10i32 + method { answer.push(33u8) }
    answer
  }
}
"#;
    let body = r#"
  let i: callbacks.Instance = callbacks.new()
  provide { callbacks.Callbacks.Nothing } {
    std.sys.Stdio.write_out("nothing ${callbacks.ask(mut i, 1i32, 2i32)} used ${callbacks.used(mut i)}\n")?
  }
  provide { Objects } {
    let answer = callbacks.ask(mut i, 1i32, 2i32).to_u64()
    let (at, len) = ((answer >> 32).to_u32().to_i32(), (answer & 0xffff_ffffu64).to_u32().to_i32())
    std.sys.Stdio.write_out(callbacks.bytes(i, at, len))?
    std.sys.Stdio.write_out(" used ${callbacks.used(mut i)}\n")?
    std.sys.Stdio.write_out("no memory ${callbacks.ask(mut i, 100i32, 0i32)}\n")?
    std.sys.Stdio.write_out("outside ${callbacks.outside(mut i)}\n")?
  }
"#;
    let result = Command::new(build_with("callbacks", &[library("callbacks")], objects, body, "")).output().unwrap();
    let expected = "nothing 0 used 0\nrequest!!!!!!!!!!!! used 19\nno memory 0\n";
    assert_eq!((String::from_utf8_lossy(&result.stdout).as_ref(), result.status.code()), (expected, Some(101)));
}
