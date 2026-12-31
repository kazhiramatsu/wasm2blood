# Checking TypeScript projects with tsrs

The [tsrs workflow](../.github/workflows/tsrs.yml) runs on Linux in GitHub Actions. Use a clean job for a new revision or build configuration. The commands below run in the job. The harness rejects local tsrs builds and measurements.

## Run the published module

The default input is `@tsrs/wasm@7.1.0`. The harness checks the SHA-512 integrity of the npm archives. The native reference is the matching `@tsrs/linux-*-gnu` CLI. Both use the same TypeScript library file names.

```sh
./harness.sh tsrs --pgo --thin --sources --rounds 36
./harness.sh tsrs --pgo --thin --sources --noCheck --rounds 36
./harness.sh tsrs --pgo --thin --sources --tsrs-fast --rounds 24
./harness.sh tsrs --pgo --thin --sources --parallel --rounds 24
```

- The first two commands compare single-threaded native tsrs, translated code with PGO, and translated code with PGO and ThinLTO. A separate build trains each profile on `typescript@5.9.3/lib/typescript.d.ts`. The four timed inputs never train a profile.
- The third measures `TSRS_FAST=0` and `TSRS_FAST=1` with the same executables. It also runs explicit tsrs `--fast` and `--fast false` controls. The translator always uses `--keep-malloc` for tsrs. Its unrelated `--fast` allocator is disabled.
- The fourth runs 1, 2 and 4 independent checks concurrently on the same inputs. Each batch contains four jobs. The balanced batch uses date-fns locales de, en-US, fr and ja. The mixed batch checks the four source projects below.

The commands write `summary.md` and machine-readable TSV files under `target/harness/tsrs-bench/`. Collect them after each comparison because the next command reuses the directory. The primary figures are medians of fresh processes with warm file caches, including startup, file access and exit. Translation, compilation and training are separate. The single-thread comparisons use one logical CPU, with `--singleThreaded` and `RAYON_NUM_THREADS=1` on the native side and `BLOOD_THREADS=1` for Blood. The npm Wasm module has a single guest thread. ARM64 uses the user-space instruction counter. On x64 the single-thread harness also runs Cachegrind separately when hardware counts are unavailable.

`--sources` checks the .ts entry points of jsonc-parser 3.3.1, TSDoc 0.16.0, date-fns 4.1.0 and its locales. Their [pinned inputs and options](blood/tsrs_fixtures.blood) use strict checking, `--noEmit`, `--skipLibCheck true` and no incremental compilation. Omitting `--sources` selects the older type-intensive workloads. Each engine must agree on version, input files, exit status and diagnostics, including a type error that produces TS2322. The `--noCheck` control verifies that a syntax error still produces TS1109. This control includes parsing, binding, module resolution, global diagnostics and process overhead. The separate phase table comes from tsrs diagnostics outside the timed runs.

## Run a check or a batch

Use an absolute path to a fixed, trusted project tree. Every batch item must include `--noEmit`.

```sh
./harness.sh tsrs-run "$PROJECT" --noEmit --strict src/main.ts
BLOOD_THREADS=4 TSRS_FAST=1 ./harness.sh tsrs-run "$PROJECT" \
    --noEmit --strict src/main.ts --blood-next \
    --noEmit --strict tests/check.ts
```

[The host](tsrs/main.blood) passes the project root, flags and arguments using the request format of [tsrs_wasm](https://github.com/oxc-project/tsrs/blob/v7.1.0/crates/tsrs_wasm/src/lib.rs). `--blood-next` separates independent invocations. Blood takes the next job when a worker finishes. Each invocation owns its memory, file descriptors, environment snapshot and captured streams. The host replays replies in request order and returns the first failing status in that order. Set `TSRS_BENCH_TRACE=1` to record worker IDs. The native comparison starts one single-threaded CLI process per job. Its reported maximum child RSS cannot represent the combined peak of all children.

The converter's `--fs-import tsrs_host:fs` adds the Blood `std.sys.Fs` requirement to that host stub and the functions that can reach it. No import acquires this requirement from its name alone. [The adapter](tsrs/imports.blood) implements read, stat, directory listing and path resolution for these fixtures. It rejects writes, parent traversal and symbolic links. Linux caches at most 128 parent directory handles per check. The host assumes a static project tree and does not provide an isolation boundary for untrusted projects.

## Rebuild the input

```sh
./harness.sh tsrs-wasm
./harness.sh tsrs --pgo --thin --variants --sources --rounds 30
./harness.sh runtimes wasmtime
./harness.sh tsrs --wasmtime --variants --sources --rounds 30
```

The rebuild uses [upstream v7.1.0](https://github.com/oxc-project/tsrs/tree/a65767fabed748f84e7293abfa4c853a02f560be) in the runner's temporary directory, its locked dependencies, rustc 1.100.1 and Binaryen 133. The [Blood harness](blood/tsrs_wasm.blood) follows the [official build script](https://github.com/oxc-project/tsrs/blob/v7.1.0/tools/wasm/build.sh). It records input sizes and SHA-256 hashes and checks whether the size-oriented rebuild matches npm byte for byte.

| Input | Rust opt-level | Binaryen | Target |
|---|---|---|---|
| `s-s` | s | -Os | wasm32-wasip1 |
| `3-s` | 3 | -Os | wasm32-wasip1 |
| `3-3` | 3 | -O3 | wasm32-wasip1 |
| `3-raw` | 3 | Strip debug and producer metadata | wasm32-wasip1 |

Use `--input 3-s` in place of `--variants` to compare a single build with npm. For large builds, first compile each variant in a separate job using `./harness.sh tsrs-run --input 3-s "$RUNNER_TEMP" --noEmit --version`. Restore the matching `target/harness/tsrs-3-s/app/pgo-thin` executable in the comparison job. `./harness.sh tsrs-wasm --simd128` enables SIMD for the size-oriented `s-s-simd128` and speed-oriented inputs such as `3-3-simd128`. The Wasmtime comparison uses a [small C++ adapter](programs/tsrs_wasmtime.cpp) with the same host ABI and precompiles the modules before timing. Only load AOT images built within the job.

## Profile indirect calls

```sh
./harness.sh tsrs --trace-indirect
./harness.sh tsrs --input promoted --sources --rounds 36
./harness.sh runtimes wasmtime
./harness.sh tsrs --wasmtime --input promoted --sources --rounds 36
```

1. The converter resolves Wasm operand stacks into [IR nodes](../converter/ir.blood). A training translation with `--trace-calls` records the byte offset of each ordinary indirect call through the first fixed table. Its `indirect_profile(instance)` returns one tab-separated row per instruction offset and table index, followed by the count. The harness captures this from a single run on the held-out TypeScript declarations in `target/harness/tsrs-trace/training.tsv`.
2. The [rewriter](../converter/promotion.blood) applies `--promote-calls PROFILE` to the original input and writes a new Wasm file. An eligible site has at least 500 calls and one table index accounts for at least 90%. The converter validates the bodies and resolves the actual target in the current module. It skips mutable, imported, exported and 64-bit tables, unmatched signatures, nulls and modules using a GC heap.
3. A typed Wasm `if` takes the arguments already on the operand stack. A temporary i32 saves the index. A hit executes a direct call. A miss restores the index and executes the original indirect call, including its trap behavior. The rewriter keeps function and table indices unchanged. Use linked modules without offset-dependent debugging or relocation data. The pass preserves custom sections verbatim and does not adjust their internal offsets.
4. The harness validates `target/harness/tsrs-promoted/compiler.wasm` with `wasm-tools validate`. Both timing commands use this file without counters. Blood builds an independent PGO profile for each side. This optimization remains opt-in.

## Shared-memory experiment

An independent project batch does not subdivide one compilation. For the latter, `./harness.sh tsrs-wasm --threads` builds the upstream `wasm32-wasip1-threads` input with a pinned nightly toolchain. `./harness.sh tsrs --wasi-threads --rounds 6` uses a separate host. Guest Rayon threads receive new instances attached to one shared memory. The host checks atomic waits and worker entry points. This experiment uses strict memory checks, a bounded worker queue and a process per request. It is excluded from the ordinary single-thread and batch runs.
