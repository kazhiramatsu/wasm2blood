# wasm2blood

## What is wasm2blood?

wasm2blood turns a WebAssembly module into a [Blood](https://blood-lang.org) source package you can compile and call like any other Blood library, without FFI.

We owe the core idea and much of the design to [@goccy](https://github.com/goccy) and [wasm2go](https://github.com/goccy/wasm2go). Seeing Wasm modules turn into ordinary Go packages inspired us to bring the same approach to Blood. Thank you, @goccy, for sharing your work.

[Quick Start](#quick-start) · [Examples](#examples) · [Performance](#performance) · [Compatibility & Limitations](#compatibility--limitations)

## Why wasm2blood?

- **Reuse existing libraries.** Compile C, C++ or Rust to Wasm once. The Blood compiler builds the generated package alongside your application.
- **Make access explicit.** Generated packages declare `caps: []`. Your application decides which host services to provide and which directories a module can open.
- **Measure the cost.** CI tracks execution time, peak memory and instruction counts on real workloads. It measures translation and compilation separately.

## Quick Start

Use Linux (x86-64 or ARM64) or macOS (Apple Silicon). You need Git, `curl`, `shasum`, `tar` and a native toolchain. On Ubuntu, install `clang` and `lld`. On macOS, install the Xcode Command Line Tools. The first run downloads and verifies the [pinned Blood compiler](harness/blood.txt).

```sh
git clone https://github.com/kazhiramatsu/wasm2blood.git
cd wasm2blood
./wasm2blood example
```

The last line should read `394954 bytes`. The command translates [zstd.wasm](tests/fixtures/zstd.wasm), compiles the [example](examples/zstd.blood) and decompresses [words.zst](tests/fixtures/words.zst). Look in `target/harness/example/` to see the generated `zstd` package and the `app` that calls it.

To use `wasm2blood` from any directory, add the checkout to your shell’s `PATH`. The launcher builds the converter for you.

```sh
export PATH="$PWD:$PATH"
wasm2blood --help
```

From the directory that contains your own `mylib.wasm`, generate a Blood package in `./mylib/`.

```sh
wasm2blood mylib.wasm --strict -o mylib
```

The [package guide](docs/usage.md) shows how to add a generated package to a Blood workspace and call its exports. Use `--strict` for bounds checks against the current size of linear memory. By default, some out-of-bounds accesses inside the reserved address range do not trap. See [known limits](docs/compatibility.md#known-limits).

## Examples

### Decompressing a zstd frame

The [complete program](examples/zstd.blood) reads a file in Blood. The generated library only sees the bytes copied into its memory. Once you have allocated the input and output buffers, call the Wasm export by name.

```blood
zstd.write_bytes(mut i, from, packed)
let written = zstd.ZSTD_decompress(mut i, to, limit, from, size)
assert zstd.ZSTD_isError(mut i, written) == 0
let plain = zstd.read_bytes(i, to, written)
```

### Checking TypeScript projects with tsrs

The [Build tsrs workflow](https://github.com/kazhiramatsu/wasm2blood/actions/workflows/tsrs.yml) packages [tsrs 7.1.0](https://github.com/oxc-project/tsrs/tree/v7.1.0) for Linux ARM64 and x64. See the [tsrs guide](harness/TSRS.md) to run a downloaded build or reproduce the benchmarks.

In a Linux GitHub Actions job, set `PROJECT` to the absolute path of a fixed, trusted source tree. The [read-only host](harness/tsrs/imports.blood) rejects parent traversal and symbolic links below that root.

```sh
./wasm2blood tsrs-run "$PROJECT" --noEmit --strict src/main.ts
BLOOD_THREADS=4 TSRS_FAST=1 ./wasm2blood tsrs-run "$PROJECT" \
    --noEmit --strict src/main.ts --blood-next --noEmit --strict tests/check.ts
```

`--blood-next` separates independent checks. Each gets its own instance, and the [worker pool](harness/tsrs/main.blood) returns results in request order. A single check still uses one worker. `TSRS_FAST=1` selects the tsrs `--fast` preset. Both examples keep the Wasm module’s own allocator.

### More projects

- [Wrap C++ classes](docs/usage.md#libraries-wrapped-by-wasmify) with [@goccy’s wasmify](https://github.com/goccy/wasmify) and the [Blood plugin for protoc](wasmify/).
- [blood-linux](https://github.com/kazhiramatsu/blood-linux) uses wasm2blood to run a Linux kernel inside an ordinary process.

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

With `--shared`, Blood workers share the linear memories the module declares as shared. Each worker owns its instance, globals and tables. Use `--shared-with` to [share memory across generated packages](docs/threads.md#sharing-one-memory-across-packages).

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

In a separate [tsrs benchmark](harness/TSRS.md#one-check-on-one-logical-cpu), the published Wasm translated by wasm2blood took **1.49× the time of the published native binary on ARM64** and **1.48× on x64**. These are geometric means across four TypeScript entry points on one logical CPU.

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

Run `./wasm2blood converter` to build the [standalone converter](docs/usage.md#standalone-converter). The [development guide](docs/development.md) covers the harness, [CI](.github/workflows/ci.yml) and performance checks. Run test suites, benchmarks and large builds on GitHub Actions.

This repository has no project-wide license file. The [third-party fixtures](tests/fixtures/README.md) list their sources and licenses. [tsrs archives](harness/TSRS.md) include the upstream `LICENSE` and `NOTICE` files.
