# wasm2blood

## What is wasm2blood?

wasm2blood turns a WebAssembly module into a [Blood](https://blood-lang.org) source package you can compile and call like any other Blood library, without FFI.

> We owe the core idea and much of the design to [@goccy](https://github.com/goccy) and [wasm2go](https://github.com/goccy/wasm2go). Seeing Wasm modules turn into ordinary Go packages inspired us to bring the same approach to Blood. Thank you, @goccy, for sharing your work.

[Quick Start](#quick-start) · [Examples](#examples) · [Performance](#performance) · [Compatibility & Limitations](#compatibility--limitations)

## Why wasm2blood?

- **Reuse existing libraries.** Compile C, C++ or Rust to Wasm once. The Blood compiler builds the generated package alongside your application.
- **Make access explicit.** Generated packages declare `caps: []`. Your application decides which host services to provide and which directories a module can open.
- **Measure the cost.** CI tracks execution time, peak memory and instruction counts on real workloads. It measures translation and compilation separately.

## Quick Start

Use Linux (x86-64 or ARM64) or macOS (Apple Silicon). You need Git, `curl`, `tar`, `shasum` and a native toolchain. On Ubuntu, install `clang` and `lld`. On macOS, install the Xcode Command Line Tools.

### 1. Translate a module

Try the bundled [zstd library](tests/fixtures/zstd.wasm). The first invocation downloads and verifies the [pinned Blood compiler](harness/blood.txt) and builds the converter.

```sh
git clone https://github.com/kazhiramatsu/wasm2blood.git
cd wasm2blood
./wasm2blood tests/fixtures/zstd.wasm -o target/zstd --strict
```

The output directory `target/zstd/` is a Blood package. Its manifest is `package.blood` and its public functions are in `lib.blood`. The directory name determines the package name unless you pass `--name`.

### 2. Call an export from Blood

[Add the package to your workspace](docs/usage.md#translate-a-module), create an instance and call its exported functions. This helper copies the compressed bytes into the instance and returns the decompressed frame.

```blood
fn decompress(packed: [u8], limit: i32) -> Vec<u8> {
    let i: zstd.Instance = zstd.new()
    let size: i32 = packed.len().to_i32()
    let from: i32 = zstd.malloc(mut i, size)
    let to: i32 = zstd.malloc(mut i, limit)
    zstd.write_bytes(mut i, from, packed)
    let written: i32 = zstd.ZSTD_decompress(mut i, to, limit, from, size)
    assert zstd.ZSTD_isError(mut i, written) == 0
    zstd.read_bytes(i, to, written)
}
```

### 3. Choose which host services to provide

The zstd library only needs the bytes you pass in. For modules that read files or use the clock, [choose a WASI layer and directories](#choose-what-the-module-can-access). The `--strict` flag above checks accesses against the current size of linear memory. In default mode some accesses beyond that size may succeed inside the reserved address range. See [known limits](docs/compatibility.md#known-limits).

To use the [standalone converter](docs/usage.md#standalone-converter) from any directory, add the binary built in step 1 to your `PATH`.

```sh
export PATH="$PWD/target/converter:$PATH"
wasm2blood --help
```

## Examples

### Decompress a file

The [example program](examples/zstd.blood) reads [words.zst](tests/fixtures/words.zst) and calls the helper above. Run it from the repository root.

```sh
./examples/zstd
```

It prints `394954 bytes`. The [example runner](examples/zstd) creates a complete workspace in `target/harness/example/` so you can inspect both the application and its dependency.

### Use your own Wasm module

```sh
wasm2blood mylib.wasm -o vendor/mylib --strict
```

The generated package exposes the module’s exports. If it imports functions from your application, fill in the stubs in `vendor/mylib/imports.blood`. Regenerating the package preserves your [host bindings](docs/usage.md#instances-and-imports).

If those functions need to keep a buffer, a cache or a file handle between calls, add [`--host-state HostState`](docs/usage.md#host-state). Define the fields in `imports.blood`, pass the value to `new` and use `g.host` in the imports. Each instance owns its state.

### Built with wasm2blood

| Project | What it does |
|---|---|
| [blood-linux](https://github.com/kazhiramatsu/blood-linux) | Runs a Linux kernel inside an ordinary process. |
| [blood-tsrs](https://github.com/kazhiramatsu/blood-tsrs) | Checks TypeScript projects with a read-only host and a pool of Blood workers. |
| [Blood plugin for protoc](wasmify/) | [Wraps C++ classes](docs/usage.md#libraries-wrapped-by-wasmify) described by [@goccy’s wasmify](https://github.com/goccy/wasmify). |

## Using Wasm from Blood

### Choose what the module can access

A function that reaches [WASI](docs/usage.md#wasi) declares `needs { Wasi }`. Supply `Wasi.Nothing` for empty input and deterministic clocks and random numbers, or `Wasi.Process` to use the host process. File access is separate. For a command that opens files, you can expose a read-only site and a writable scratch directory.

```blood
let i = app.new([app.Directory { name: "/", path: "site" },
                 app.Directory { name: "/tmp", path: scratch, writable: true }])
provide { app.Wasi.Process } { app._start(mut i) }
app.close_files(mut i)
```

Use directories that untrusted processes cannot change during a call. The [WASI guide](docs/usage.md#wasi) explains the path checks and their limits.

### Catch Wasm exceptions in Blood

An export that can throw declares `fails { Exception }`. A Blood caller can handle a particular [exception tag](docs/usage.md#exceptions), propagate others and keep using the instance.

```blood
let size = app.parse(mut i, at, len) catch {
    e => if e.tag == app.TAG_syntax_error { report(e.x0.to_i32()) } else { fail e }
}
```

### Threads

With `--shared`, Blood workers share the linear memories the module declares as shared. Each worker owns its instance, globals and tables. Use `--shared-with` to [share memory across generated packages](docs/threads.md#sharing-one-memory-across-packages), or `--shared-host` to [supply a custom shared memory backend](docs/threads.md#custom-shared-memory-backends).

<details>
<summary>Increment a shared counter from two workers</summary>

Assemble this module as `bank.wasm` and translate it with `wasm2blood bank.wasm --shared -o bank`. The counter starts at zero. The workers receive 0 and 1 in either order.

```wat
(module
  (memory 1 3 shared)
  (func (export "increment") (result i32)
    (i32.atomic.rmw.add (i32.const 0) (i32.const 1))))
```

```blood
let memory = bank.shared_memory(1, 3) // initial and maximum size in 64 KiB pages
provide { std.tasks.PoolTasks } {
    let old = std.tasks.run_workers(2) { _ =>
        let i = bank.new_in(memory)
        let value = bank.increment(mut i)
        bank.close_instance(move i)
        value
    }
    assert old[0] + old[1] == 1
}
memory.release()
```

</details>

#### Sharing several memories

Pass one handle per shared memory to `new_in` in memory-index order. Omit private memories. The [shared memory guide](docs/threads.md) explains handle lifetimes and synchronization.

<details>
<summary>Copy a message from a 32-bit inbox to a 64-bit outbox</summary>

Translate this module with `wasm2blood router.wasm --shared -o router`. Memory 0 is private, memory 1 is the inbox and memory 2 is the outbox.

```wat
(module
  (memory 1 2)
  (memory $inbox 1 2 shared)
  (memory $outbox i64 1 3 shared)
  (func (export "relay")
    (memory.copy $outbox $inbox (i64.const 12) (i32.const 0) (i32.const 4))))
```

```blood
let sender = router.new()
let inbox = router.memory_handle(sender)
let outbox = router.memory_handle_2(sender)
let worker = router.new_in(inbox, outbox)
inbox.release()
outbox.release()
router.write_bytes_1(mut sender, 0, b"ping")
router.relay(mut worker)
router.close_instance(move worker)
assert router.read_bytes_2(sender, 12i64, 4i64) == b"ping"
router.close_instance(move sender)
```

</details>

## Performance

Across [eight CI workloads](https://github.com/kazhiramatsu/wasm2blood/blob/kpi/KPI.md), the generated programs ran faster and used less peak memory than both the default and `-pure` modes of [wasm2go v0.9.1](https://github.com/goccy/wasm2go). The chart uses `-pure` as the baseline. Lower is better.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kazhiramatsu/wasm2blood/kpi/comparison-dark.svg">
  <img alt="Run time, peak memory and instructions of each workload, relative to wasm2go in -pure mode" src="https://raw.githubusercontent.com/kazhiramatsu/wasm2blood/kpi/comparison-light.svg">
</picture>

These figures cover execution. Building large generated packages can take considerably more time and memory. See [all benchmarks](docs/performance.md) for the default-mode comparison, native code, other runtimes and build costs.

In a separate [TypeScript benchmark](https://github.com/kazhiramatsu/blood-tsrs/blob/main/BENCHMARKS.md#wasmer-and-wasmtime-results), the generated tsrs checker took **58.0% of Wasmer's time and 75.2% of Wasmtime's time on ARM64**. On x64 the figures were **59.2% and 71.3%**. All three used the same tsrs 7.1.0 Wasm. These are geometric means over four full checks on one logical CPU. Timing includes process startup and excludes compilation. The native Rust release was fastest on both CPUs.

## Compatibility & Limitations

wasm2blood reads binary WebAssembly modules. It supports [WASI Preview 1](docs/usage.md#wasi) with a 32-bit memory 0. Sockets, `proc_raise` and WebAssembly components are unsupported. Check the [official test results](docs/compatibility.md#official-test-suite) and [known limits](docs/compatibility.md#known-limits) before choosing a mode.

- `--strict` checks memory bounds and atomic alignment and follows stricter floating-point rules. `--shared` implies `--strict`.
- `--keep-malloc` preserves the module’s allocator. The converter’s [`--fast` option](docs/usage.md#the-risks-of---fast) makes `free` a no-op. Resetting the arena while pointers are live corrupts data.
- Unsupported functions normally stop translation. With `--allow-unsupported`, those functions trap when called.

### What works

The [extension tests](harness/blood/extension_tests.blood) check the status column. The [thread examples](harness/blood/sharing_tests.blood) above also run in CI.

| Extension | Part of | Status | Notes |
|---|---|---|---|
| Sign extension | Wasm 2.0 | ✅ works | |
| Saturating conversions | Wasm 2.0 | ✅ works | |
| SIMD | Wasm 2.0 | ✅ works | All 236 [`v128` instructions](docs/performance.md#simd) |
| Bulk memory | Wasm 2.0 | ✅ works | |
| Multiple results | Wasm 2.0 | ✅ works | Functions and blocks, including block parameters |
| Reference types | Wasm 2.0 | ✅ works | Multiple tables and [host references](docs/usage.md#references) |
| Extended constant expressions | Wasm 3.0 | ✅ works | |
| Relaxed SIMD | Wasm 3.0 | ✅ works | All 20 instructions, deterministic profile with `--strict` |
| Exceptions | Wasm 3.0 | ✅ works | [`try_table` and legacy `try`/`catch`](docs/usage.md#exceptions) |
| Threads | Proposal | 🟡 partly | All atomic instructions, [host-managed workers](#threads) |
| Tail calls | Wasm 3.0 | ✅ works | [Stack use and limits](docs/usage.md#tail-calls) |
| 64-bit memory | Wasm 3.0 | ✅ works | [64-bit addresses and table indices](docs/how-it-works.md#memory) |
| Several memories | Wasm 3.0 | ✅ works | [Private and shared memories](#sharing-several-memories) |
| Typed function references | Wasm 3.0 | ✅ works | [Function calls](docs/usage.md#references) |
| Garbage collection | Wasm 3.0 | ✅ works | [Structs, arrays and `i31`](docs/usage.md#garbage-collection) |
| Wide arithmetic | Proposal | ✅ works | 128-bit sums, differences and products |

## How it works

1. The [converter](converter/) validates the module, traces calls from exports and removes unreachable functions.
2. It lowers Wasm stack instructions into an intermediate representation, then rewrites deeply nested control flow for Blood.
3. It emits Blood source files in parallel, including the [runtime helpers](runtime/) the module needs. The Blood compiler builds the package with your application.

See [how it works](docs/how-it-works.md) for the representation of linear memory, objects and control flow.

## Development & License

The [development guide](docs/development.md) covers the harness, [CI](.github/workflows/ci.yml) and performance checks. Run test suites, benchmarks and large builds on GitHub Actions.

This repository has no project-wide license file. The [third-party fixtures](tests/fixtures/README.md) list their sources and licenses.
