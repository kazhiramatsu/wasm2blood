# tsrs 7.1.0 on Linux with wasm2blood

On four TypeScript entry points, a single check through wasm2blood took **1.49× the time of native tsrs on ARM64** and **1.48× on x64**. The largest repeatable improvements came from initialization and the Blood build. Rebuilding the Rust input with SIMD reduced elapsed time by another 1–2% on average. The published Wasm remains the default.

## Build and use

Run [Build tsrs](https://github.com/kazhiramatsu/wasm2blood/actions/workflows/tsrs.yml) manually. Choose `npm`, `source` or `simd128`. One x64 job prepares the module and both CPU jobs check its SHA-256 before translating it. Download the `tsrs-linux-ARM64` or `tsrs-linux-X64` artifact, unzip it and extract the tarball. Keep the tarball if you need the build after CI artifacts expire.

The [Blood build script](https://github.com/kazhiramatsu/wasm2blood/blob/main/harness/blood/tsrs_build.blood) runs through the repository’s `./wasm2blood` command. In a clean Ubuntu 24.04 GitHub Actions job with Clang 18, LLD 18, the Clang profile runtime and LLVM 18 on PATH, choose one of these commands.

```sh
ulimit -s 262144
./wasm2blood tsrs-build                 # published @tsrs/wasm@7.1.0
./wasm2blood tsrs-build --from-source   # reproduce the published Wasm on Linux x64
./wasm2blood tsrs-build --simd128       # rebuild on Linux x64 with +simd128
```

Add `--wasm-only` to stop after writing `target/harness/tsrs-input-<module>/tsrs.wasm`. The [source build](https://github.com/kazhiramatsu/wasm2blood/blob/main/harness/blood/tsrs_wasm.blood) uses Git and rustup. It checks out [tsrs a65767f](https://github.com/oxc-project/tsrs/tree/a65767fabed748f84e7293abfa4c853a02f560be) under `RUNNER_TEMP` and follows the [release recipe](https://github.com/oxc-project/tsrs/blob/a65767fabed748f84e7293abfa4c853a02f560be/tools/wasm/build.sh). It uses Rust 1.100.1, `wasm32-wasip1`, `opt-level=s`, fat LTO, one codegen unit and Binaryen 133 `-Os`. The SIMD build adds `-C target-feature=+simd128`.

| Module | Bytes | SHA-256 |
|---|---:|---|
| npm and source | 10,201,598 | `7fe978aa6c8af729e6cf65372693ae385daffd872d0351d13fd0c130f611149f` |
| simd128 | 10,170,886 | `16b2ec4e179774fdb269941290e7c9e32cfe4b7d2ea93fc2e10c8c5ea7eaadea` |

The converter keeps the guest allocator and supplies `std.sys.Fs` to `tsrs_host:fs` and its callers. Blood uses ThinLTO for both the instrumented and final builds. Profile-guided optimization (PGO) trains on `typescript@5.9.3/lib/typescript.d.ts`, separate from the measured projects. A successful build checks the version, a valid input and a two-request batch with a TS2322 diagnostic and exit status 2.

The output is `target/harness/tsrs-wasm2blood-7.1.0-linux-<cpu>-<module>.tar.gz`. The archive includes the executable, the input Wasm, build details, this guide, upstream `LICENSE` and `NOTICE` files and checksums. Inside the extracted directory, verify the files and run the executable as follows. Set `PROJECT` to the absolute path of a fixed, trusted source tree. The read-only host expects `--noEmit` and rejects parent traversal and symbolic links below the project root. Keep the tree unchanged throughout the check.

```sh
sha256sum -c SHA256SUMS
exe="$PWD/tsrs"
cd "$PROJECT"
export TSRS_BENCH_ROOT="$PWD"
"$exe" --noEmit --strict src/main.ts
BLOOD_THREADS=4 TSRS_FAST=1 "$exe" --blood-batch \
  --noEmit --strict src/main.ts --blood-next --noEmit --strict tests/check.ts
```

From the checkout in CI, `./wasm2blood tsrs-run "$PROJECT" --noEmit src/main.ts` reuses the most recently built executable in the job or builds the default on first use. It infers batch mode from `--blood-next`. A separate Wasm instance owns each check and Blood replays output in request order.

## One check on one logical CPU

The [December 2026 comparison](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52925214186) used Linux ARM64 (Neoverse N2) and x64 (Xeon 6975P-C), Blood 0.0.28 and the published native Linux tsrs 7.1.0. The [input definitions](https://github.com/kazhiramatsu/wasm2blood/blob/495333e/harness/blood/tsrs_fixtures.blood) pin the source revisions and flags. Two entry points come from the same date-fns tree. The main sample focuses on implementation files and excludes the earlier declaration-heavy Effect workload.

| Source | Entry point | Project files | ARM64 native / npm / SIMD (ms) | x64 native / npm / SIMD (ms) |
|---|---|---:|---:|---:|
| [jsonc-parser 3.3.1](https://github.com/microsoft/node-jsonc-parser/tree/3c9b4203d663061d87d4d34dd0004690aef94db5) | `src/main.ts` | 6 | 11.881 / 16.277 / 16.055 | 8.660 / 11.967 / 11.738 |
| [TSDoc 0.16.0](https://github.com/microsoft/tsdoc/tree/b6cf4d23d01bc4536985007a36eea9ba63972e01) | `tsdoc/src/index.ts` | 58 | 22.830 / 33.100 / 32.462 | 16.490 / 23.584 / 23.956 |
| [date-fns 4.1.0](https://github.com/date-fns/date-fns/tree/313b902b9a72c64501074db9bc2b9897d2db5140) | `src/index.ts` | 308 | 58.251 / 90.470 / 87.617 | 41.324 / 62.103 / 60.479 |
| date-fns locales | `src/locale/index.ts` | 542 | 116.832 / 188.763 / 184.931 | 85.958 / 137.236 / 135.831 |

Both Wasm columns use wasm2blood. The official Node.js wrapper runs in a separate, unpinned comparison in the linked CI run. Each cell reports medians over 36 rounds, rotating through all six orders. Each process starts fresh with warm file caches. Elapsed time includes startup, file access and exit. It excludes translation, compilation and PGO training. Native uses `--singleThreaded` and `RAYON_NUM_THREADS=1`. Blood uses `BLOOD_THREADS=1`. All processes share affinity to one logical CPU. All three use the default tsrs preset.

We checked file lists, diagnostics and exit status separately. Each timed check used `--noEmit --strict --incremental false --pretty false --target ES2022 --module ESNext --moduleResolution bundler --skipLibCheck true`. The library was `ES2022` for the first two entries and `ES2022,ESNext.Intl,DOM` for date-fns.

| Geometric mean of per-entry median time ratios | ARM64 | x64 |
|---|---:|---:|
| npm / native | 1.494 | 1.476 |
| SIMD / native | 1.462 | 1.461 |
| npm / native with `--noCheck` | 1.416 | 1.474 |
| SIMD / native with `--noCheck` | 1.373 | 1.411 |

`--version` is excluded from the means. `--noCheck` still includes file resolution, parsing, binding and global diagnostics. Separate `--diagnostics` runs on ARM64 put date-fns parse plus bind at 28 / 42 / 40 ms and checking at 25 / 41 / 40 ms, in the same order as above. On x64 these were 21 / 32 / 31 ms and 18 / 27 / 27 ms. Both stages contribute to the gap.

On date-fns, median peak RSS was 43.19 / 38.99 / 38.98 MB on ARM64 and 45.90 / 41.02 / 41.01 MB on x64. For the smaller jsonc-parser input, the native process used less memory on both CPUs.

## Fast preset and independent checks

The [same run](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52925214186) checked both settings for 24 rounds. With the published Wasm, `TSRS_FAST=1` and the tsrs flag `--fast` produced matching diagnostic counters. `--fast false` overrode the environment. For example, date-fns reported 43,768 symbols in normal mode and 22,906 in fast mode on ARM64. The preset changes checker behavior. The converter's separate `--fast` bump allocator stays disabled.

| Single check, four-entry geometric mean | ARM64 | x64 |
|---|---:|---:|
| Native fast / native normal | 1.014 | 0.991 |
| wasm2blood fast / wasm2blood normal | 1.017 | 1.023 |
| wasm2blood fast / native fast | 1.488 | 1.523 |

Fast mode helped the large locales entry by 2.0% on ARM64 and 2.7% on x64 through wasm2blood. The smaller inputs took longer and raised the overall average.

For parallel work, we ran four independent checks on the date-fns locale entry points `de`, `en-US`, `fr` and `ja` with `TSRS_FAST=1`. The table gives medians of 24 batches including startup. Native ran one single-threaded CLI process per check. The Blood pool schedules separate requests. One project still runs on one worker.

| CPU | Blood 1 / 2 / 4 workers (ms) | Speedup at 4 | Blood peak RSS 1 → 4 (MB) | Native at 4 (ms) |
|---|---:|---:|---:|---:|
| ARM64 | 118.984 / 64.539 / 49.449 | 2.406× | 29.15 → 56.32 | 39.262 |
| x64 | 97.289 / 69.014 / 55.192 | 1.763× | 31.32 → 57.70 | 42.047 |

In a batch with the four differently sized inputs from the first table, four workers gave 1.575× on ARM64 and 1.350× on x64. The largest request limits how soon the batch can finish.

## Which changes helped

Each row compares the new condition with its own control in the same job. The numbers are elapsed time ratios, so smaller is better. Runner CPUs and baselines varied. The rows overlap and should be read separately.

| Comparison | ARM64 | x64 |
|---|---:|---:|
| [SIMD initialization, PGO and ThinLTO together vs initial release build](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52913690264) | 0.739 | 0.798 |
| [Copy suitable data segments from string literals](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52912911724) | 0.971 | 0.960 |
| [Reuse open parent directories](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52915557479) | 0.975 | 0.979 |
| [Use the same Blood service providers for training and workers](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52917014433) | 0.978 | 0.980 |
| [Release and refill the directory cache at 128 handles](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52918691582) | 0.964 | 0.964 |

[Decoding packed data in 12-byte chunks](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52900613663) reduced `--version` time from 9.685 to 4.251 ms on ARM64 and from 7.723 to 4.098 ms on x64. Instruction counts fell from 108.83 to 13.79 million and from 110.48 to 14.57 million respectively. This initialization runs in the host and also benefits modules built without Wasm SIMD.

tsrs already uses an [arena](https://github.com/oxc-project/tsrs/blob/v7.1.0/crates/tsrs_core/src/arena.rs) for nodes and symbols. In an [earlier declaration-heavy sample](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52904955527), adding a second bump allocator reduced instructions by 2–3% but raised peak RSS by about 29–38%. Time ratios were 1.011 on ARM64 and 1.023 on x64. The build uses `--keep-malloc`.

## Rust and Wasm options

| Change to the input, full checks | ARM64 | x64 |
|---|---:|---:|
| [Rust `opt-level=3` vs `s`, Binaryen `-Os`](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52918863770) | 1.006 | 0.982 |
| [Binaryen `-O3` vs `-Os`, Rust `3`](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52918863770) | 1.011 | 1.002 |
| [Strip only vs Binaryen `-Os`, Rust `3`](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52918863770) | 1.007 | 1.007 |
| [Add `+simd128` to Rust `3` and Binaryen `-O3`](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52919885414) | 0.954 | 0.976 |
| [Add `+simd128` to Rust `s` and Binaryen `-Os`](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52925214186) | 0.979 | 0.990 |
| [Specialize 51 indirect calls in the published Wasm using a profile and guards](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52921631710) | 0.982 | 1.012 |

Rust `3` grew the `-Os` module from 10,201,598 to 13,189,078 bytes. With `--noCheck` it took 1.026× and 1.018× as long as Rust `s`. The optional SIMD build keeps the release size settings. It reduced instructions on all four entries on both CPUs. On date-fns the change was 500.48 → 487.19 million retired user instructions on ARM64 and 556.61 → 538.08 million instructions in separate Cachegrind runs on x64. TSDoc took 1.6% longer on x64 despite fewer instructions. With `--noCheck` the SIMD time ratios averaged 0.969 and 0.958.

The guarded calls barely changed date-fns instruction counts (500.35 → 500.49 million on ARM64 and 555.95 → 554.71 million on x64). The same rewrite gave a [0.997 time ratio in Wasmtime AOT](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52923315183) on ARM64. We left the rewrite out of the converter.

## Comparing two hosts for the same Wasm

In an [earlier ARM64 run](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52915879148), both hosts compiled the published module before timing. Wasmtime 52.0.1 AOT took 2.091× the published native time and wasm2blood took 1.601×. With `--noCheck` the ratios were 2.024 and 1.587. The Wasmtime host, file access, WASI and profile training differed. This comparison measures the two complete programs. It cannot separate Rust code generation from the cost of either host.

## Where the native advantage remains

The [published Linux build](https://github.com/oxc-project/tsrs/blob/v7.1.0/.github/workflows/release.yml#L130-L134) uses PGO and BOLT. In a [three-way ARM64 comparison](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52917974707), an ordinary Cargo release build from the same revision took 1.148× the published native time. wasm2blood took 1.244× the Cargo release time. Matching that control would require reducing the elapsed time of the translated program by 19.6% (1 − 1/1.244). That comparison includes other build differences and does not isolate either tool.

[Hardware counters on a Neoverse V3](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52923315183/job/163855405959) give another view of date-fns. Each value is a median of six user-mode measurements on one logical CPU, in millions. The events were measured in separate passes.

| Event | Published native | Cargo release | wasm2blood |
|---|---:|---:|---:|
| Instructions | 276.34 | 336.48 | 500.39 |
| L1 instruction cache misses | 4.10 | 7.01 | 8.41 |
| L1 data read misses | 1.18 | 1.13 | 1.14 |
| Front-end stall cycles | 22.69 | 36.72 | 37.92 |

The two release builds differ substantially in instruction delivery. The translated program executes about 164 million more instructions than ordinary Cargo release while their front-end stalls are close. The counters alone cannot assign the extra instructions to linear memory, the Rust compiler or the Blood backend.

The [lowering pass](https://github.com/kazhiramatsu/wasm2blood/blob/main/converter/lower.blood) already converts the Wasm operand stack into expressions and temporaries. Linear memory remains visible. For example, in the ARM64 build above, [function 2157](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52910904665) maps to `tsrs_binder::Binder::declare_symbol_ex`. These instructions check the incoming memory view in its prologue, with intervening register saves omitted.

```asm
mov  x8, #0x1000000
movk x8, #0x1, lsl #32
cmp  x1, x8
b.ne 0x6bbc6c
```

[`own`](https://github.com/kazhiramatsu/wasm2blood/blob/main/runtime/memory.blood) checks the fixed view length `0x101000000`. The [32-bit reservation](https://github.com/kazhiramatsu/wasm2blood/blob/main/runtime/memory32.blood) allows the compiler to eliminate many individual slice checks. The converter's `--strict` mode also checks the currently accessible pages. Replacing guest addresses with host pointers would require preserving aliasing, `memory.grow` and the applicable trap behavior. One future experiment could promote a temporary only after proving its address cannot escape and all accesses are accounted for. These measurements do not establish how much that would save.

## Repeating the comparison

The [historical workflow](https://github.com/kazhiramatsu/wasm2blood/blob/495333e/.github/workflows/tsrs.yml) and [measurement harness](https://github.com/kazhiramatsu/wasm2blood/tree/495333e/harness/blood) record the benchmark commands and validation. The manual workflow on main builds and checks packages. For a future Rust or LLVM comparison, keep the tsrs revision, input projects, allocator, PGO training set and Blood version fixed. Reproduce the two reference hashes first. Record the new toolchain, target features, module size and hash separately, then compare the new and reference builds in the same CI job. Rotate the execution order and retain elapsed time, instructions and peak RSS alongside diagnostic and file-list checks. These numbers apply to this release and these inputs.
