//! Lets the plugin in `wasmify/` make a package for a C++ library that wasmify has wrapped, and uses it from Blood.
//!
//! `fixtures/simplelib.request` is what protoc sends to a plugin. Like the tests of the libraries, this needs Blood 0.0.26.

use std::{
    env, fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

const EXPECTED: &str = "\
add 42.0, version 1
results 1.5 2.0, of nothing 0
Result: 2.5
history [1.5, 2.5, 3.5], then []
name greeter
total 60 after 3 calls of 42
child 7 persist
dog canis 4 shiba -7 canis
product tea 3
3 shapes
area 3.141592653589793, a circle: true
area 5.5, a circle: false
## title
logger 7: hello from Blood
level 7
";

fn output(command: &mut Command, input: &[u8]) -> Vec<u8> {
    let shown = format!("{command:?}");
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap_or_else(|e| panic!("{shown}: {e}"));
    child.stdin.take().unwrap().write_all(input).unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success(), "{shown} failed\n{}", String::from_utf8_lossy(&result.stdout));
    result.stdout
}

fn blood() -> Command {
    Command::new(env::var("BLOOD").unwrap_or("blood".into()))
}

fn number(bytes: &mut &[u8]) -> usize {
    let (mut value, mut shift) = (0, 0);
    loop {
        let byte = bytes[0];
        *bytes = &bytes[1..];
        value |= usize::from(byte & 127) << shift;
        shift += 7;
        if byte < 128 {
            return value;
        }
    }
}

/// The fields of a protobuf message that hold bytes.
fn fields(mut bytes: &[u8]) -> Vec<(usize, &[u8])> {
    let mut found = vec![];
    while !bytes.is_empty() {
        let key = number(&mut bytes);
        let len = number(&mut bytes);
        // The number of a field of type 0 is its value.
        if key & 7 == 2 {
            found.push((key >> 3, &bytes[..len]));
            bytes = &bytes[len..];
        }
    }
    found
}

/// Asks the plugin for a package in `dir`. Returns its message if it refuses.
fn generate(plugin: &Path, options: &str, dir: &Path) -> Result<(), String> {
    let mut request = fs::read("tests/fixtures/simplelib.request").unwrap();
    // The options are field 2. Of a field that is there twice, the last one counts.
    request.extend([2 << 3 | 2, options.len() as u8]);
    request.extend(options.as_bytes());
    for (field, value) in fields(&output(&mut Command::new(plugin), &request)) {
        if field == 1 {
            return Err(String::from_utf8(value.to_vec()).unwrap());
        }
        let file = fields(value);
        let path = dir.join(std::str::from_utf8(file[0].1).unwrap());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, file[1].1).unwrap();
    }
    Ok(())
}

#[test]
fn a_package_for_a_cpp_library() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("wasmify");
    let _ = fs::remove_dir_all(&dir);
    let app = dir.join("app");
    fs::create_dir_all(&app).unwrap();
    let plugin = dir.join("protoc-gen-wasmify-blood");
    output(blood().current_dir("wasmify").args(["build", "-o"]).arg(&plugin), &[]);

    assert_eq!(generate(&plugin, "names=calc", &dir), Err("unknown option \"names=calc\"; there are name=PACKAGE, wasm=PACKAGE and wasi=false".into()));
    generate(&plugin, "name=calc,wasm=simplelib", &dir).unwrap();
    // Methods of a second base class would write to wrong places.
    let library = fs::read_to_string(dir.join("calc/lib.blood")).unwrap();
    assert!(library.contains("pub fn Product.set_named_name(") && !library.contains("pub fn Product.set_priced_price("));

    output(Command::new(env!("CARGO_BIN_EXE_wasm2blood")).arg("tests/fixtures/simplelib.wasm").arg("-o").arg(dir.join("simplelib")), &[]);
    fs::write(dir.join("workspace.blood"), "Workspace {\n    members: [\"simplelib\", \"calc\", \"app\"]\n}\n").unwrap();
    let deps = ["simplelib", "calc"].map(|name| format!("Dep {{ name: \"{name}\", source: .Path {{ path: \"../{name}\" }}, caps: [] }}")).join(", ");
    fs::write(app.join("package.blood"), format!("Package {{\n    name: \"app\"\n    version: \"0.1.0\"\n    entry: \"app.main\"\n    deps: [{deps}]\n}}\n"))
        .unwrap();
    fs::copy("tests/wasmify.blood", app.join("main.blood")).unwrap();
    output(blood().current_dir(&app).args(["build", "-o", "app"]), &[]);
    assert_eq!(String::from_utf8(output(&mut Command::new(app.join("app")), &[])).unwrap(), EXPECTED);
}
