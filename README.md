# wasm2blood

wasm2blood translates a WebAssembly module into a [Blood](https://blood-lang.org) source package. Compile a C, C++ or Rust library to Wasm, and Blood can use it without FFI. Generated packages have `caps: []`: they cannot touch files, the network or the clock.

> This is work in progress. [What works](#what-works) lists what is covered.

## Performance

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../kpi/comparison-dark.svg">
  <img alt="Run time, peak memory and instructions of each workload, relative to wasm2go in -pure mode" src="../kpi/comparison-light.svg">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../kpi/goasm-dark.svg">
  <img alt="Run time, peak memory and instructions of each workload, relative to wasm2go in its default mode" src="../kpi/goasm-light.svg">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../kpi/progress-dark.svg">
  <img alt="Ratios to wasm2go from the first commit to the latest" src="../kpi/progress-light.svg">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../kpi/wavm-dark.svg">
  <img alt="Run time and instructions of each workload, relative to WAVM, with marks for native builds" src="../kpi/wavm-light.svg">
</picture>

GitHub Actions measures all of this again on every push to `main`. The numbers are in [KPI.md](../kpi/KPI.md) and the data behind the charts is in [history.tsv](../kpi/history.tsv), both on the `kpi` branch.

The comparison covers both modes of wasm2go v0.9.1. `-pure` writes Go source. The default mode runs the Go compiler during translation and writes its output as assembly. At run time, wasm2blood needs less time, less peak memory and fewer instructions than either mode in all eight workloads.

Translation alone takes less than 1/80 of the time of either mode, but only because wasm2blood leaves optimization to the Blood compiler. This is the total for translating zstd and building it, with Go's standard library already compiled:

| | wasm2blood | wasm2go `-pure` | wasm2go default |
|---|---:|---:|---:|
| Time | 2.4 s | **1.3 s** | 5.0 s |
| Peak memory | about 280–340 MB | **about 140 MB** | about 155 MB |

**In total, `-pure` is faster, and both modes of wasm2go need less memory.** These numbers are for a machine that has not built anything yet. Blood takes about 240 MB even for an empty program (about 145 MB from the second project on). Most of the rest goes into one huge function in zstd, because wasm2blood does not split Wasm functions. The time of the default mode includes about 3 s of compiling for two CPU architectures during translation, so building a package that is already generated takes less.

[WAVM](https://github.com/WAVM/WAVM) is a Wasm runtime that optimizes with LLVM. It is the target because it came out [fastest in one benchmark](https://00f.net/2026/06/23/webassembly-runtimes-2026/) for Wasm without extensions. It compiles ahead of time here, and only execution is compared. "Native" is the same C source built directly with `clang -O3`, which shows how much room is left. For `zstd` it is the official library from Rust's `zstd` crate instead. We believe that gap is so large because the 64-bit build reads 64 bits at a time, and the Wasm version 32.

## Usage

```sh
cargo build --release
target/release/wasm2blood zstd.wasm -o vendor/zstd
```

Add the output directory to the members of your Blood workspace and declare it as a dependency.

```blood
let i: zstd.Instance = zstd.new()
let p: i32 = zstd.malloc(mut i, 100i32)
zstd.write_bytes(mut i, p, bytes)
let view: [u8] = zstd.bytes(i, p, 100i32)      // reads without copying
let copy: Vec<u8> = zstd.read_bytes(i, p, 100i32)
```

Each Wasm export becomes a function of the same name. Names that collide with a Blood keyword or an internal name get a `_` (`buf` → `buf_`). If the module has imports, wasm2blood writes a skeleton to `imports.blood` for you to fill in. Translating again does not overwrite `package.blood` or `imports.blood`.

## What happens to `malloc`

| Option | `malloc` | Meant for |
|---|---|---|
| none | replaced with an arena that reuses freed memory by itself | normal use |
| `--fast` | replaced with a plain bump arena | people who understand the risks below |
| `--keep-malloc` | unchanged | comparing and debugging |

**Without an option**, `malloc` is only replaced when that is known to be safe: `malloc`, `free`, `calloc` and `realloc` must all be identified, and nothing else may use the original allocator. Otherwise the module keeps its own `malloc`, and wasm2blood tells you why. For modules without function names, pass the function indices, e.g. `--malloc-fns malloc=75,free=78,calloc=80,realloc=81`.

### Risks of `--fast`

`--fast` makes allocation as cheap as it gets, but you manage the lifetime of the memory. In the JSON workloads it is only a few percent faster than the default, so try the default first. Use `--fast` only if you can check these three points yourself.

1. **`free` does nothing.** Memory keeps growing until you call `arena_reset`.
2. **Using an old pointer after a reset corrupts data.** There is no error.
3. **This includes pointers that the library keeps for itself.** If it stores a cache or the like in global variables, a reset breaks that too.

```blood
let mark: i32 = cjson.arena_mark(i)
// handle one request
cjson.arena_reset(mut i, mark)
```

In every mode, the damage stays inside the linear memory of that instance. Blood's own memory is not affected.

## How it works

1. **Reading** (`module.rs`, `calls.rs`): validates the module with `wasmparser` and drops unused functions.
2. **Building the IR** (`lower.rs`, `ir.rs`): builds each function in a bump arena of 16-byte nodes with 32-bit ids. Ids carry a lifetime, so taking one out of its function is a compile error.
3. **Writing** (`emit.rs`, `package.rs`): translates functions in parallel and writes them as they are done. The result does not depend on the number of threads.
4. **Rebuilding deep nesting** (`structure.rs`): in Wasm, every case of a `switch` ends a block of its own, so a large `switch` nests hundreds of blocks deep, but Blood 0.0.26 accepts at most 93 nested `if`s. Functions that nest deeper are rebuilt from their control flow, with a method based on Norman Ramsey's [Beyond Relooper](https://doi.org/10.1145/3547621). The cases then stand next to each other in the arms of a `match`, and what they share follows behind them. The largest function of SQLite goes from over 190 levels to 42. If even that nests too deeply, the function becomes a state machine: numbered sections that a `match` moves between.

Linear memory reserves 4 GiB + 16 MiB of virtual memory and is passed as a slice argument. Any 32-bit address plus a constant offset of up to 8 MiB is within its length, so the Blood compiler can drop almost all bounds checks. Only pages that are touched take physical memory.

## What works

- **Supported**: the WebAssembly MVP (integers, floats, control flow, memory, indirect calls), sign extension, saturating conversions, `memory.copy`, `memory.fill`
- **Not supported**: SIMD, threads, exceptions, GC, reference types, multiple results, bulk table operations, passive data segments, imports other than functions, WASI. wasm2blood stops with a list of the functions that need them. With `--allow-unsupported`, these functions become ones that trap when called.

### Official test suite

The [official tests](https://github.com/WebAssembly/spec/tree/wg-2.0/test/core) for WebAssembly 2.0 have 26,798 assertions without SIMD. wasm2blood runs 22,941 of them and passes all (with `--strict`). The others are out of scope because they

- use features listed above as not supported,
- link several modules together, or
- test the syntax of the text format, while wasm2blood reads only binaries.

The same tests also run without options, to make sure that the default differs from the specification only in the two points below, out-of-bounds accesses and NaN. Run them with `cargo harness spec`.

### Known limits

- **Large modules**: translating 10 MB of Wasm takes only about 0.1 s, but Blood then has a lot to do. With an earlier version of the output for esbuild (37 MB), `blood check` took about three and a half minutes and 10 GB of memory.
- **Out-of-bounds accesses**: by default, an access beyond `memory.size` does not trap as long as it stays inside the reserved range. The sandbox holds, but this is not what the specification says. Pass `--strict` to trap as specified, which is slower.
- **Reserving 4 GiB on Linux**: this may fail if `vm.overcommit_memory` is 0 and RAM and swap together are below 4 GiB, or if it is 2.
- **NaN**: by default, arithmetic on a signaling NaN may return a signaling NaN, unlike the specification. `--strict` follows the specification.

## Development

wasm2blood **must be faster than both modes of wasm2go and use less peak memory**, for running and for translating, each judged by its worst workload. The total of translating and building is only recorded, for the reasons above. CI fails if a condition is missed or a value gets worse than in the previous commit. The goal lies beyond that: as fast as WAVM, or faster.

```sh
cargo harness setup         # download pinned versions of Blood and wasm2go and the sample modules into .tools (your home stays clean)
cargo harness check         # formatting, lints, all tests
cargo harness spec          # the official WebAssembly tests (a few minutes)
cargo harness measure       # measure and judge the KPIs, draw the charts
cargo harness definitions   # how each KPI is measured
```

Every `cargo harness` command checks the size of the build caches and clears `target` above 2 GB and Blood's cache above 1 GB.

`check` and `measure` are heavy, so normally leave them to GitHub Actions. `cargo test` alone only needs Blood 0.0.26, in `PATH` or named by the environment variable `BLOOD`.
