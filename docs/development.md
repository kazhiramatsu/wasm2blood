# Development

[Back to wasm2blood](../README.md)

For both execution and translation, wasm2blood **must be faster and use less peak memory than both modes of wasm2go** on every workload. See the [KPI definitions](../harness/blood/kpi.blood). CI fails if that is not the case, or if a tracked value gets worse than in the previous commit. GitHub's hosts differ in speed, so run times are compared with the latest commit measured on the same processor. The time and memory for translation plus build are recorded but not judged, as they mostly depend on the Blood compiler. The long-term goal is to match WAVM everywhere.

`harness.sh` downloads the pinned Blood compiler, builds the harness with it, and runs it. Use `./harness.sh converter` for a local build. Run test suites, fuzzing, benchmarks and large builds on GitHub Actions. The [CI workflow](../.github/workflows/ci.yml) sets up the additional tools for those jobs.

```sh
./harness.sh setup          # download the pinned tools and sample modules into .tools
./harness.sh check          # types, lints, worker tests and the official thread scripts
./harness.sh spec           # official WebAssembly tests (takes a few minutes)
./harness.sh wasi           # official tests for WASI
./harness.sh wasi --shared  # the same programs with shared memories
./harness.sh fuzz           # random modules, compared with Wasmtime
./harness.sh modules        # valid and damaged modules: does the converter refuse the right ones?
./harness.sh converter      # build the converter into target/converter
./harness.sh example        # translate zstd and run the bundled Blood program
./harness.sh tsrs-build     # package the tsrs executable and Wasm module on Linux in GitHub Actions
./harness.sh sharing        # zstd and atomic updates with one or two workers
./harness.sh speed          # time the converter with different numbers of threads
./harness.sh measure        # measure and judge the KPIs, draw the charts
./harness.sh extensions     # measure only what uses SIMD, exceptions, tail calls, 64-bit memory or objects
./harness.sh definitions    # explain how each KPI is measured
./harness.sh blood          # is there a newer release of Blood? --update pins it
```

Run test suites, random tests, benchmarks and large builds on GitHub Actions. Locally, use `./harness.sh converter` to build the converter or `./harness.sh spec --mode strict NAME` to check a single script you just wrote.

The `fuzz --count N` command collects N modules with at least one result, exception or trap to check. If Wasmtime exhausts its stack on the first call, the harness replaces that module. If this happens later, the harness keeps the answers to the earlier calls.

Use `./harness.sh fuzz --mode shared` to replay each eligible random module once for each distinct memory with a declared maximum. All indices of the same imported memory switch to shared together. If several memories have a maximum, the harness also shares them all together. With three or more, it then leaves each one private in turn. The original binary stays intact. The harness compares the results and the contents of all exported memories, including the private ones, with Wasmtime. Add `--again` to replay the last batch. The `spec` command accepts `strict`, `normal`, `restructured`, `state_machines` and `x64` (SIMD scripts).

On GitHub Actions, run `./harness.sh sharing --rounds 21` to reproduce the [shared memory measurements](threads.md#concurrency-tests-and-performance). The harness rotates the order of nine workloads and reports medians.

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
