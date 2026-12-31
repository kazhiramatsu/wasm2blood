# Development

[Back to wasm2blood](../README.md)

For both execution and translation, wasm2blood **must be faster and use less peak memory than both modes of wasm2go** on every workload. See the [KPI definitions](../harness/blood/kpi.blood). CI fails if that is not the case, or if a tracked value gets worse than in the previous commit. GitHub's hosts differ in speed, so run times are compared with the latest commit measured on the same processor. The time and memory for translation plus build are recorded but not judged, as they mostly depend on the Blood compiler. The long-term goal is to match WAVM everywhere.

The [checkout launcher](../wasm2blood) calls [harness.sh](../harness.sh) to download the pinned Blood compiler and run the Blood harness. The [CI workflow](../.github/workflows/ci.yml) also uses `./harness.sh` directly. Both entry points accept the development commands below.

```sh
./wasm2blood setup          # download the pinned tools and sample modules into .tools
./wasm2blood check          # types, lints, worker tests and the official thread scripts
./wasm2blood spec           # official WebAssembly tests (takes a few minutes)
./wasm2blood wasi           # official tests for WASI
./wasm2blood wasi --shared  # the same programs with shared memories
./wasm2blood fuzz           # random modules, compared with Wasmtime
./wasm2blood modules        # check acceptance of valid and damaged modules
./wasm2blood converter      # build the converter into target/converter
./wasm2blood example        # translate zstd and run the bundled Blood program
./wasm2blood tsrs-build     # package the tsrs executable and Wasm module on Linux in GitHub Actions
./wasm2blood sharing        # zstd and atomic updates with one or two workers
./wasm2blood speed          # time the converter with different numbers of threads
./wasm2blood measure        # measure and judge the KPIs, draw the charts
./wasm2blood extensions     # measure only what uses SIMD, exceptions, tail calls, 64-bit memory or objects
./wasm2blood definitions    # explain how each KPI is measured
./wasm2blood blood          # is there a newer release of Blood? --update pins it
```

Run test suites, random tests, benchmarks and large builds on GitHub Actions. Locally, use `./wasm2blood converter` to build the converter or `./wasm2blood spec --mode strict NAME` to check a single script you just wrote.

The `fuzz --count N` command collects N modules with at least one result, exception or trap to check. If Wasmtime exhausts its stack on the first call, the harness replaces that module. If this happens later, the harness keeps the answers to the earlier calls.

Use `./wasm2blood fuzz --mode shared` to replay each eligible random module once for each distinct memory with a declared maximum. All indices of the same imported memory switch to shared together. If several memories have a maximum, the harness also shares them all together. With three or more, it then leaves each one private in turn. The original binary stays intact. The harness compares the results and the contents of all exported memories, including the private ones, with Wasmtime. Add `--again` to replay the last batch. The `spec` command accepts `strict`, `normal`, `restructured`, `state_machines` and `x64` (SIMD scripts).

On GitHub Actions, run `./wasm2blood sharing --rounds 21` to reproduce the [shared memory measurements](threads.md#concurrency-tests-and-performance). The harness rotates the order of nine workloads and reports medians.

| Workload | What the timer covers | What the harness checks |
|---|---|---|
| zstd with private or shared memory | Two decompressions of `words.zst` with the same Wasm binary and allocator, using `--strict --keep-malloc` or `--shared` | Output hash and page count |
| Updates with one or two workers | Worker startup and 65,536 atomic updates to one counter | Total and each worker's own words |
| Two counters with one or two workers | Worker startup and classifying 262,144 bytes by their low bit | Each counter ends at 131,072 |
| Copies between shared memory32 and memory64 | 200,000 copies of 4 bytes or 2,048 copies of 128 KiB | The destination matches the source after timing |
| 16 instances sharing a page | 32 batches, including creation, growth of two private buffers, transfers through the shared page, verification and closing | Every instance retains its own result |

Instruction counts and peak memory cover the entire process, including all workers. A missing instruction counter is reported as `unavailable`.

Blood is released almost daily. If there is a newer version than the pinned one, a daily run on GitHub Actions tests wasm2blood with it.

The harness clears `target` when it exceeds 2 GB, and Blood's cache when it exceeds 1 GB.
