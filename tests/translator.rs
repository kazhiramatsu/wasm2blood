//! Checks on the translator that do not need a Blood compiler.

use std::collections::BTreeMap;
use wasm2blood::{Allocator, Error, Options, Report, malloc::Family, translate};

fn options() -> Options {
    Options {
        name: "x".into(),
        allocator: Allocator::Auto,
        family: None,
        threads: 1,
        allow_unsupported: false,
        state_machines: false,
        restructure: false,
        strict: false,
        low_memory_unused: 0,
    }
}

fn run(wasm: &[u8], options: &Options) -> Result<(Report, BTreeMap<String, String>), Error> {
    let mut files = BTreeMap::new();
    let report = translate(wasm, options, &mut |name, text| {
        files.insert(name.to_string(), text.to_string());
        Ok(())
    })?;
    Ok((report, files))
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/tests/fixtures/{name}.wasm", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn code(wat: &str) -> String {
    run(&wat::parse_str(wat).unwrap(), &options()).unwrap().1.remove("code_0.blood").unwrap()
}

#[test]
fn output_does_not_depend_on_threads() {
    let wasm = fixture("zstd");
    let one = run(&wasm, &options()).unwrap().1;
    for threads in [2, 7] {
        assert!(run(&wasm, &Options { threads, ..options() }).unwrap().1 == one, "{threads} threads");
    }
}

#[test]
fn source_stays_below_ten_times_the_module() {
    for name in ["zstd", "cjson", "hash_blake3", "hash_sha256"] {
        let wasm = fixture(name);
        let files = run(&wasm, &options()).unwrap().1;
        let code: usize = files.iter().filter(|f| f.0.starts_with("code_")).map(|f| f.1.len()).sum();
        assert!(code < wasm.len() * 10, "{name}: {code} bytes from {}", wasm.len());
    }
}

#[test]
fn damaged_modules_are_errors() {
    let wasm = fixture("cjson");
    for cut in (0..wasm.len()).step_by(211) {
        assert!(run(&wasm[..cut], &options()).is_err() || cut <= 8, "cut at {cut}");
    }
    // Any outcome but a panic is fine for flipped bytes: many still give a valid module.
    for at in (8..wasm.len()).step_by(37) {
        let mut damaged = wasm.clone();
        damaged[at] ^= 0x55;
        let _ = run(&damaged, &options());
    }
}

#[test]
fn shared_globals_are_refused() {
    let mut wasm = wat::parse_str("(module (global i32 (i32.const 5)))").unwrap();
    assert!(run(&wasm, &options()).is_ok());
    let flags = wasm.windows(3).position(|w| w == [0x7f, 0, 0x41]).unwrap() + 1;
    wasm[flags] = 2;
    assert_eq!(run(&wasm, &options()).err().unwrap().to_string(), "shared globals are not supported");
}

#[test]
fn forward_jumps_become_ifs() {
    let code = code(
        r#"(module (func (export "f") (param i32) (result i32)
            (block $out (br_if $out (local.get 0)) (local.set 0 (i32.const 7)))
            (local.get 0)))"#,
    );
    assert!(code.contains("if v0 == 0 {") && !code.contains("while") && !code.contains("br"), "{code}");
}

#[test]
fn jumps_across_loops_use_the_flag() {
    let code = code(
        r#"(module (func (export "f") (param i32)
            (block $out (loop $again
                (br_if $out (i32.eqz (local.get 0)))
                (local.set 0 (i32.sub (local.get 0) (i32.const 1)))
                (br $again)))))"#,
    );
    assert!(code.contains("let br: i32 = 0i32") && code.contains("continue"), "{code}");
}

#[test]
fn a_loop_may_begin_with_another() {
    let wasm = wat::parse_str(
        r#"(module (func (export "f") (param i32)
            (loop $outer
                (loop $inner (br_if $inner (local.tee 0 (i32.sub (local.get 0) (i32.const 1)))))
                (local.set 0 (i32.add (local.get 0) (i32.const 5)))
                (br_if $outer (i32.and (local.get 0) (i32.const 2))))))"#,
    );
    let code = run(&wasm.unwrap(), &Options { restructure: true, ..options() }).unwrap().1.remove("code_0.blood").unwrap();
    assert_eq!(code.matches("while true").count(), 2, "{code}");
}

/// A function that branches on `index` with `cases` cases and a default.
fn table(index: &str, cases: u32) -> String {
    let arms: String = (0..cases).map(|case| format!(" {}", case % 2)).collect();
    code(&format!(
        r#"(module (memory 1) (func (export "f") (param i32) (result i32) (local i32)
            (block (block (block {index} (br_table{arms} 2))
                (return (i32.const 10))) (return (i32.const 11))) (i32.const 12)))"#
    ))
}

#[test]
fn tables_on_bytes_have_no_default() {
    let byte = "(i32.load8_u (local.get 0))";
    for index in [byte.to_string(), "(i32.and (local.get 0) (i32.const 255))".into(), format!("(local.set 1 {byte}) (local.get 1)")] {
        let code = table(&index, 100);
        assert!(code.contains(".to_u8() {") && code.contains("| 255u8 =>") && !code.contains("_ =>"), "{code}");
    }
    // The values of the byte, not of the index.
    let code = table(&format!("(i32.sub {byte} (i32.const 3))"), 100);
    assert!(code.contains(" 3u8 | 5u8 ") && code.contains(" 0u8 | 1u8 | 2u8 | 103u8 "), "{code}");
    let word = "(local.set 1 (i32.load (local.get 0))) (local.get 1)";
    for (index, cases) in [("(local.get 0)", 100), (byte, 10), (word, 100), ("(i32.and (local.get 0) (i32.const 511))", 100)] {
        assert!(table(index, cases).contains("_ =>"));
    }
}

#[test]
fn pending_reads_are_saved_before_writes() {
    let code = code(
        r#"(module (memory 1) (func (export "f") (param i32) (result i32)
            (i32.load (local.get 0))
            (i32.store (local.get 0) (i32.const 5))
            (local.get 0)
            (local.set 0 (i32.const 9))
            (i32.add)))"#,
    );
    let order = ["s0i32 = ld32(m, v0, 0)", "st32(mut m, v0, 0, 5i32)", "s1i32 = v0", "v0 = 9i32", "(s0i32 + s1i32)"];
    let found: Vec<_> = order.iter().map(|line| code.find(line).unwrap_or_else(|| panic!("no {line} in\n{code}"))).collect();
    assert!(found.is_sorted(), "{code}");
}

#[test]
fn unsupported_functions_are_named() {
    let wasm = wat::parse_str(r#"(module (func (export "bad") (result v128) (v128.const i32x4 0 0 0 0)) (func (export "good")))"#).unwrap();
    let error = run(&wasm, &options()).err().unwrap().to_string();
    assert!(error.contains("1 function(s)") && error.contains("bad"), "{error}");
    let (report, _) = run(&wasm, &Options { allow_unsupported: true, ..options() }).unwrap();
    assert_eq!(report.unsupported.len(), 1);
}

#[test]
fn different_imports_never_share_a_host_function() {
    let wasm = wat::parse_str(
        r#"(module
            (import "a_b" "c" (func $x)) (import "a" "b_c" (func $y)) (import "a_b" "c" (func $z)) (import "a_b" "c" (func $w (param i32)))
            (func (export "f") (call $x) (call $y) (call $z) (call $w (i32.const 1))))"#,
    )
    .unwrap();
    let files = run(&wasm, &options()).unwrap().1;
    let stubs = &files["imports.blood"];
    // $x and $z are the same import; $y differs in its name and $w in its type.
    assert_eq!(stubs.matches("priv fn import_").count(), 3, "{stubs}");
    let calls: Vec<&str> = files["lib.blood"].lines().filter_map(|l| l.split_once("{ import_")?.1.split_once('(')).map(|c| c.0).collect();
    assert_eq!(calls, ["a_b_c", "a_b_c_1", "a_b_c", "a_b_c_3"]);
}

#[test]
fn only_what_comes_to_wasi_needs_the_service() {
    let wasm = wat::parse_str(
        r#"(module
            (import "wasi_snapshot_preview1" "fd_write" (func $write (param i32 i32 i32 i32) (result i32)))
            (import "wasi_snapshot_preview1" "fd_close" (func $close (param i32) (result i32)))
            (import "wasi_snapshot_preview1" "path_open" (func $open (param i32) (result i32)))
            (import "wasi_snapshot_preview1" "random_get" (func $other_type (param i64) (result i32)))
            (type $f (func (result i32))) (type $g (func (param i32) (result i32))) (type $h (func (param i64) (result i32)))
            (memory 1) (table 3 funcref) (elem (i32.const 0) $print $id $long)
            (func $print (type $f) (call $write (i32.const 1) (i32.const 0) (i32.const 0) (i32.const 0)))
            (func $id (type $g) (local.get 0))
            (func $long (type $h) (i32.const 1))
            (func (export "direct") (result i32) (call $print))
            (func (export "through_the_table") (result i32) (call_indirect (type $f) (i32.const 0)))
            (func (export "other_types") (result i32) (i32.add (call_indirect (type $g) (i32.const 1) (i32.const 1)) (call_indirect (type $h) (i64.const 1) (i32.const 2))))
            (func (export "no_files") (result i32) (i32.add (call $open (i32.const 1)) (call $close (i32.const 1))))
            (func (export "own") (result i32) (call $other_type (i64.const 1)))
            (func (export "_initialize") (drop (call $print))))"#,
    )
    .unwrap();
    let (report, files) = run(&wasm, &options()).unwrap();
    let asking: Vec<&str> = files["lib.blood"]
        .lines()
        .filter(|l| l.contains(" needs { Wasi } {"))
        .filter_map(|l| l.strip_prefix("pub fn ")?.split_once('('))
        .map(|p| p.0)
        .collect();
    assert_eq!(asking, ["new", "direct", "through_the_table"], "{}", files["lib.blood"]);
    // What WASI does not have like that is left to the host.
    assert_eq!((report.imports, files["imports.blood"].matches("priv fn ").count()), (1, 1));
    assert!(files["wasi.blood"].contains("import_wasi_snapshot_preview1_path_open(mut m: [u8], mut g: G, p0: i32) -> i32 { 8i32 }"));
    // Nor is there anything about WASI without such imports.
    assert!(!run(&fixture("zstd"), &options()).unwrap().1.contains_key("wasi.blood"));
}

#[test]
fn callbacks_need_their_service_and_the_allocator() {
    let wat = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/callbacks.wat")).unwrap();
    let (report, files) = run(&wat::parse_str(&wat).unwrap(), &options()).unwrap();
    let asking = |lib: &str, clause: &str| lib.lines().filter(|l| l.starts_with("pub fn ") && l.contains(clause)).count();
    let lib = &files["lib.blood"];
    assert_eq!((asking(lib, " needs { Callbacks } {"), asking(lib, " needs ")), (2, 2), "{lib}");
    assert_eq!((report.imports, files.contains_key("imports.blood")), (0, false));
    // An allocator that says something by WASI makes every callback need that as well.
    let speaking = wat
        .replace("(memory (export", "(import \"wasi_snapshot_preview1\" \"fd_write\" (func $write (param i32 i32 i32 i32) (result i32)))\n(memory (export")
        .replace("(return (i32.const 0))", "(return (call $write (i32.const 2) (i32.const 0) (i32.const 0) (i32.const 0)))");
    let lib = &run(&wat::parse_str(speaking).unwrap(), &options()).unwrap().1["lib.blood"];
    assert_eq!((asking(lib, " needs { Callbacks, Wasi } {"), asking(lib, " needs { Wasi } {")), (2, 1), "{lib}");
    // Without a function that gives memory, it is an import like any other.
    let (report, files) = run(&wat::parse_str(wat.replace("wasm_alloc", "other")).unwrap(), &options()).unwrap();
    assert_eq!((report.imports, files.contains_key("callbacks.blood")), (1, false));
}

// ---- malloc ----

/// `$inner` stands for the state an allocator keeps; `extra` is the rest of the program.
fn allocator_module(extra: &str) -> Vec<u8> {
    wat::parse_str(format!(
        r#"(module (memory 1)
            (func $inner (result i32) (i32.load (i32.const 16)))
            (func $malloc (param i32) (result i32) (call $inner))
            (func $free (param i32) (drop (call $inner)))
            (func (export "work") (result i32) (call $malloc (i32.const 8)))
            (func (export "release") (param i32) (call $free (local.get 0)))
            {extra})"#
    ))
    .unwrap()
}

#[test]
fn malloc_is_replaced_when_nothing_else_uses_it() {
    let (report, files) = run(&allocator_module(""), &options()).unwrap();
    assert_eq!(report.allocator, Allocator::Auto);
    assert_eq!(report.dead, 1, "the original allocator should be dropped");
    assert!(files["code_0.blood"].contains("heap_malloc(") && files["code_0.blood"].contains("heap_free("));
}

#[test]
fn a_shared_allocator_is_left_alone() {
    // For example aligned_alloc, which hands out blocks that the new free would not understand.
    let wasm = allocator_module(r#"(func $aligned_alloc (export "aligned_alloc") (param i32 i32) (result i32) (call $inner))"#);
    let (report, _) = run(&wasm, &options()).unwrap();
    assert_eq!(report.allocator, Allocator::Original);
    assert!(report.allocator_note.contains("inner"), "{}", report.allocator_note);
    let error = run(&wasm, &Options { allocator: Allocator::Fast, ..options() }).err().unwrap().to_string();
    assert!(error.contains("--fast") && error.contains("inner"), "{error}");
}

#[test]
fn a_module_without_names_keeps_its_allocator() {
    let wasm = fixture("zstd");
    assert_eq!(run(&wasm, &options()).unwrap().0.allocator, Allocator::Original);
    assert!(run(&wasm, &Options { allocator: Allocator::Fast, ..options() }).is_err());
}

#[test]
fn given_functions_are_checked() {
    let wasm = allocator_module("");
    let with = |text| run(&wasm, &Options { family: Family::parse(text), ..options() });
    assert_eq!(with("malloc=1,free=2").unwrap().0.allocator, Allocator::Auto);
    for wrong in ["malloc=2,free=1", "malloc=1", "malloc=1,free=99"] {
        assert!(with(wrong).is_err(), "{wrong}");
    }
    assert!(Family::parse("malloc").is_none() && Family::parse("alloc=1").is_none());
}

#[test]
fn a_sign_does_not_become_part_of_a_number() {
    let code = code(r#"(module (func (export "f") (result f64) (f64.neg (f64.convert_i64_u (i64.const 5)))))"#);
    assert!(code.contains("(-(5i64.to_u64().to_f64()))"), "{code}");
}

/// Blood does not inline small functions into other units if they call each other in a circle, not even wrappers.
#[test]
fn circles_of_small_functions_are_broken() {
    let direct = code(
        r#"(module
          (func $a (export "a") (param i32) (if (local.get 0) (then (call $b (local.get 0)))))
          (func $b (param i32) (call $a (i32.sub (local.get 0) (i32.const 1)))))"#,
    );
    assert_eq!(direct.matches("@inline(never)").count(), 1, "{direct}");

    // `$c` may call itself through the table. `$d` is only called.
    let wasm = wat::parse_str(
        r#"(module
          (type $one (func (param i32)))
          (type $two (func (param i32 i32)))
          (table 2 2 funcref)
          (elem (i32.const 0) $c $d)
          (func $c (export "c") (type $one)
            (if (local.get 0) (then (call_indirect (type $one) (i32.const 1) (i32.const 0))))
            (call_indirect (type $two) (local.get 0) (local.get 0) (i32.const 1)))
          (func $d (type $two)))"#,
    )
    .unwrap();
    let files = run(&wasm, &options()).unwrap().1;
    let lib = &files["lib.blood"];
    assert!(lib.contains("@inline(never) priv fn xci0(") && lib.contains("\npriv fn xci1("), "{lib}");
}

#[test]
fn small_numbers_move_from_the_address_to_the_offset() {
    let load = |address: &str| {
        let wat = format!("(module (memory 1) (func (export \"f\") (param i64 i32) (result i64) (i64.load offset=8 {address})))");
        let text = run(&wat::parse_str(&wat).unwrap(), &Options { low_memory_unused: 1024, ..options() }).unwrap().1.remove("code_0.blood").unwrap();
        let start = text.find("ld64(").unwrap();
        text[start..].lines().next().unwrap().to_string()
    };
    let field = "(i32.wrap_i64 (i64.add (local.get 0) (i64.const 16)))";
    assert_eq!(load(field), "ld64(m, p0.to_i32(), 24)".replace("p0", "v0"));
    assert_eq!(load("(i32.add (local.get 1) (i32.const 16))"), "ld64(m, v1, 24)");
    assert_eq!(
        load("(i32.add (i32.shl (i32.and (local.get 1) (i32.const 15)) (i32.const 3)) (local.get 1))"),
        "ld64(m, v1, ((v1 & 15i32) << 3i32).to_u32().to_u64() + 8)"
    );
    // Compilers write 64 this way, and 8192.
    assert_eq!(load("(i32.sub (local.get 1) (i32.const -64))"), "ld64(m, v1, 72)");
    assert_eq!(load("(i32.wrap_i64 (i64.sub (local.get 0) (i64.const -64)))"), "ld64(m, v0.to_i32(), 72)");
    assert_eq!(load("(i32.sub (local.get 1) (i32.const 8))"), "ld64(m, (v1 - 8i32), 8)");
    // Too large, negative, or of unknown size.
    assert_eq!(load("(i32.add (local.get 1) (i32.const 1017))"), "ld64(m, (v1 + 1017i32), 8)");
    assert_eq!(load("(i32.add (local.get 1) (i32.const -8))"), "ld64(m, (v1 + (-8i32)), 8)");
    assert_eq!(load("(i32.add (local.get 1) (i32.shl (local.get 1) (i32.const 3)))"), "ld64(m, (v1 + (v1 << 3i32)), 8)");
}

/// The run that applies them takes long, so it does not start for every change of what they patch.
#[test]
fn known_mistakes_can_still_be_made() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in std::fs::read_dir(root.join("fuzz/mutants")).unwrap() {
        let path = file.unwrap().path();
        let done = std::process::Command::new("git").args(["apply", "--check"]).arg(&path).current_dir(root).output().unwrap();
        assert!(done.status.success(), "{}: {}", path.display(), String::from_utf8_lossy(&done.stderr));
    }
}
