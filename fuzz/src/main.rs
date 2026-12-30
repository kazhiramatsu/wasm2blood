//! Generates random modules, runs them in wasmtime and writes what they answered as `.wast` files, which
//! `cargo harness fuzz` then runs like the official tests.
//!
//! usage: wasm2blood-fuzz SEED COUNT DIR

mod program;

use arbitrary::Unstructured;
use std::{error::Error, fmt::Write, fs, path::Path};
use wasm_smith::{Config, Module as Generated};
use wasm2blood::{Allocator, Options, translate};
use wasmtime::{Engine, Instance, Module, Store, Trap, Val, ValType};

/// Modules in one file.
const FILE: usize = 24;
const CALLS: usize = 24;
/// Loop iterations and calls before a module stops itself, counted over all its calls.
const FUEL: u32 = 20_000;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [seed, count, dir] = &args[..] else { return Err("usage: wasm2blood-fuzz SEED COUNT DIR".into()) };
    let (count, dir) = (count.parse::<usize>()?, Path::new(dir));
    // Spread small seeds over all bits; zero would give nothing but zeros.
    let mut random = Random((seed.parse::<u64>()? + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let engine = Engine::default();
    let (mut found, mut tried, mut text) = (0, 0, String::new());
    while found < count {
        tried += 1;
        // Two thirds are made so that every mistake shows; the others are more varied in form.
        let wasm = if tried % 3 == 0 { generate(&mut random)? } else { program::generate(&mut random) };
        // Generated modules may still use what the converter does not support.
        let options = Options {
            name: "x".into(),
            allocator: Allocator::Original,
            family: None,
            threads: 1,
            allow_unsupported: false,
            state_machines: false,
            restructure: false,
            strict: true,
            low_memory_unused: 0,
        };
        if translate(&wasm, &options, &mut |_, _| Ok(())).is_err() {
            continue;
        }
        let Some(case) = run(&engine, &wasm, &mut random).map_err(|e| format!("module {tried} of seed {seed}: {e:?}"))? else { continue };
        text += &case;
        found += 1;
        if found % FILE == 0 || found == count {
            fs::write(dir.join(format!("fuzz-{seed}-{:03}.wast", (found - 1) / FILE)), &text)?;
            text.clear();
        }
    }
    println!("{found} modules from {tried}");
    Ok(())
}

fn generate(random: &mut Random) -> Result<Vec<u8>, Box<dyn Error>> {
    let config = Config {
        // What the converter does not do.
        max_imports: 0,
        exceptions_enabled: false,
        gc_enabled: false,
        memory64_enabled: false,
        multi_value_enabled: false,
        reference_types_enabled: false,
        relaxed_simd_enabled: false,
        simd_enabled: false,
        tail_call_enabled: false,
        threads_enabled: false,
        wide_arithmetic_enabled: false,
        extended_const_enabled: false,
        max_memories: 1,
        max_tables: 1,
        // Which NaN an operation gives is up to the engine.
        canonicalize_nans: true,
        // Half of the modules avoid traps, to get further.
        disallow_traps: random.below(2) == 0,
        bulk_memory_enabled: random.below(3) == 0,
        export_everything: true,
        allow_start_export: random.below(4) == 0,
        min_funcs: 1,
        max_funcs: 1 + random.below(12),
        max_instructions: 20 + random.below(400),
        max_nesting_depth: 4 + random.below(20),
        min_memories: 1,
        max_memory32_bytes: 6 << 16,
        memory_max_size_required: true,
        max_data_segments: 4,
        max_table_elements: 40,
        max_type_size: 100,
        ..Config::default()
    };
    let bytes: Vec<u8> = (0..1024 + random.below(16 << 10)).map(|_| random.next() as u8).collect();
    let mut module = Generated::new(config, &mut Unstructured::new(&bytes))?;
    module.ensure_termination(FUEL)?;
    Ok(module.to_bytes())
}

/// The module with calls and their answers, or nothing if it shows nothing.
fn run(engine: &Engine, wasm: &[u8], random: &mut Random) -> Result<Option<String>, Box<dyn Error>> {
    let module = Module::new(engine, wasm)?;
    let mut store = Store::new(engine, ());
    let Ok(instance) = Instance::new(&mut store, &module, &[]) else { return Ok(None) };
    let functions: Vec<String> = module.exports().filter(|e| e.ty().func().is_some()).map(|e| e.name().to_string()).collect();
    let memory = module.exports().find(|e| e.ty().memory().is_some()).and_then(|e| instance.get_memory(&mut store, e.name()));
    if functions.is_empty() {
        return Ok(None);
    }
    let mut text = String::from("(module binary \"");
    wasm.iter().for_each(|b| _ = write!(text, "\\{b:02x}"));
    text += "\")\n";
    for _ in 0..CALLS {
        let name = &functions[random.below(functions.len())];
        let function = instance.get_func(&mut store, name).unwrap();
        let ty = function.ty(&store);
        let arguments: Vec<Val> = ty.params().map(|ty| value(&ty, random)).collect();
        let mut results = vec![Val::I32(0); ty.results().len()];
        let mut invoke = format!("(invoke \"{}\"", escape(name));
        arguments.iter().for_each(|v| _ = write!(invoke, " {}", constant(v)));
        invoke += ")";
        match function.call(&mut store, &arguments, &mut results) {
            Ok(()) => {
                let results: Vec<String> = results.iter().map(constant).collect();
                writeln!(text, "(assert_return {invoke} {})", results.join(" "))?;
            }
            Err(error) => {
                let trap = error.downcast_ref::<Trap>().copied().ok_or("not a trap")?;
                // Where the stack ends depends on the engine.
                if trap != Trap::StackOverflow {
                    let why = if trap == Trap::MemoryOutOfBounds { "out of bounds memory access".into() } else { trap.to_string() };
                    writeln!(text, "(assert_trap {invoke} \"{why}\")")?;
                }
                // A command that traps is left out when the others run, so nothing may depend on what it did.
                return Ok(Some(text));
            }
        }
        if let Some(memory) = memory {
            let hash = memory.data(&store).iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3));
            writeln!(text, "(assert_return (invoke \"$memory\") (i64.const {}))", hash as i64)?;
        }
    }
    Ok(Some(text))
}

fn value(ty: &ValType, random: &mut Random) -> Val {
    const EDGES: [u64; 10] = [0, 1, u64::MAX, 1 << 31, 1 << 63, i32::MAX as u64, i64::MAX as u64, 65535, 65536, 0xffff_ffff_0000_0000];
    let floats = [0.0, -0.0, 1.0, -1.5, 2147483648.0, -2147483649.0, 9.3e18, 1.9e19, 1e-310, f64::INFINITY, f64::NEG_INFINITY, f64::NAN];
    let (edge, bits) = (random.below(2) == 0, random.next());
    let (bits, float) = (if edge { EDGES[random.below(EDGES.len())] } else { bits }, floats[random.below(floats.len())]);
    match ty {
        ValType::I32 => Val::I32(bits as i32),
        ValType::I64 => Val::I64(bits as i64),
        ValType::F32 => Val::F32(if edge { (float as f32).to_bits() } else { bits as u32 }),
        ValType::F64 => Val::F64(if edge { float.to_bits() } else { bits }),
        _ => unreachable!("other types are turned off"),
    }
}

/// Exact for every bit pattern.
fn constant(value: &Val) -> String {
    match *value {
        Val::I32(v) => format!("(i32.const {v})"),
        Val::I64(v) => format!("(i64.const {v})"),
        Val::F32(bits) if f32::from_bits(bits).is_nan() => format!("(f32.const {}nan:{:#x})", if bits >> 31 == 1 { "-" } else { "" }, bits & 0x7f_ffff),
        Val::F64(bits) if f64::from_bits(bits).is_nan() => format!("(f64.const {}nan:{:#x})", if bits >> 63 == 1 { "-" } else { "" }, bits & (u64::MAX >> 12)),
        Val::F32(bits) => format!("(f32.const {:e})", f32::from_bits(bits)),
        Val::F64(bits) => format!("(f64.const {:e})", f64::from_bits(bits)),
        _ => unreachable!("other types are turned off"),
    }
}

fn escape(name: &str) -> String {
    name.bytes().map(|b| format!("\\{b:02x}")).collect()
}

/// xorshift64*: the same modules on every machine.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn below(&mut self, n: usize) -> usize {
        ((self.next() >> 16) % n as u64) as usize
    }
}
