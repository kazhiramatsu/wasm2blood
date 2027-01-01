# Performance

[Back to wasm2blood](../README.md)

On our eight workloads, the generated code ran faster, used less peak memory and executed fewer instructions than both modes of [wasm2go v0.9.1](https://github.com/goccy/wasm2go/tree/v0.9.1). Its `-pure` mode writes Go source. Its default mode runs the Go compiler during translation and keeps its output as assembly.

The separate [blood-tsrs benchmark](https://github.com/kazhiramatsu/blood-tsrs#performance) compares a TypeScript checker built with wasm2blood, Wasmer LLVM and Wasmtime against the native Rust release. All three Wasm hosts use the same published module. Each check starts a process on one logical CPU. The [method](https://github.com/kazhiramatsu/blood-tsrs/blob/main/BENCHMARKS.md#comparing-wasmer-and-wasmtime) explains which costs enter the timing and how the hosts differ.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kazhiramatsu/wasm2blood/kpi/comparison-dark.svg">
  <img alt="Run time, peak memory and instructions of each workload, relative to wasm2go in -pure mode" src="https://raw.githubusercontent.com/kazhiramatsu/wasm2blood/kpi/comparison-light.svg">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kazhiramatsu/wasm2blood/kpi/goasm-dark.svg">
  <img alt="Run time, peak memory and instructions of each workload, relative to wasm2go in its default mode" src="https://raw.githubusercontent.com/kazhiramatsu/wasm2blood/kpi/goasm-light.svg">
</picture>

The chart below tracks these ratios since the first commit.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kazhiramatsu/wasm2blood/kpi/progress-dark.svg">
  <img alt="Ratios to wasm2go from the first commit to the latest" src="https://raw.githubusercontent.com/kazhiramatsu/wasm2blood/kpi/progress-light.svg">
</picture>

GitHub Actions repeats all measurements on every push to `main`. The [`kpi` branch](https://github.com/kazhiramatsu/wasm2blood/tree/kpi) holds the current numbers in [KPI.md](https://github.com/kazhiramatsu/wasm2blood/blob/kpi/KPI.md) and the data behind the charts in [history.tsv](https://github.com/kazhiramatsu/wasm2blood/blob/kpi/history.tsv).

## Compared with other runtimes and native code

The benchmarks use ahead-of-time compilation for [Wasmtime](https://github.com/bytecodealliance/wasmtime), [Wasmer](https://github.com/wasmerio/wasmer) and [WAVM](https://github.com/WAVM/WAVM). This comparison measures execution only. We included WAVM for its [performance on Wasm without extensions](https://00f.net/2026/06/23/webassembly-runtimes-2026/).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kazhiramatsu/wasm2blood/kpi/runtimes-dark.svg">
  <img alt="Run time and instructions of each workload on WAVM, Wasmer, Wasmtime and as native code, relative to wasm2blood" src="https://raw.githubusercontent.com/kazhiramatsu/wasm2blood/kpi/runtimes-light.svg">
</picture>

Across the eight workloads, wasm2blood ran faster than these runtimes or within 3% of their time. WAVM and Wasmer were within that margin on `sha256` and `blake3`. WAVM also fell within it on `md5`, `crc32` and `sqlite`, and Wasmtime on `crc32`.

- Wasmer 7.6.0 uses LLVM, its best compiler, and Wasmtime 52.0.1 its default settings.
- A call from the host into the module takes about 0.11 µs with Wasmer's C API and 0.02 µs with the other two. That is part of the time of every workload, but only matters for `json_small`, where it makes up about 7% of Wasmer's time.

The black marks show how much room is left. They stand for the same C source compiled with `clang -O3`, except for `zstd`, where they stand for the official source of the library, version 1.6.0. There is no mark for SQLite. The native zstd is much faster, probably because its 64-bit build reads 64 bits at a time and the Wasm version only 32.

## SIMD

Seven small programs written with SIMD instructions, and 50 loops that each repeat one kind of them, measure how well `v128` code is translated. Together, the loops use all 256 instructions, including the 20 of relaxed SIMD.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kazhiramatsu/wasm2blood/kpi/simd-dark.svg">
  <img alt="Run time of each SIMD program on Wasmer, Wasmtime, WAVM and as native code, relative to wasm2blood" src="https://raw.githubusercontent.com/kazhiramatsu/wasm2blood/kpi/simd-light.svg">
</picture>

- All seven **programs** ran at least as fast as in Wasmer and Wasmtime. Wasmer was within 3% on `matmul` and Wasmtime on `mesh`.
- The **loops** took 0.41× as long as in Wasmer and 0.95× as long as in Wasmtime on average. On 40 of the 50 loops, wasm2blood was faster than both runtimes or within 5%. Many use the same processor instructions as Wasmtime.
- **Ten loops** took longer than in Wasmtime, including `minmax_f32` and `minmax_f64` (about 3.1×), `nearest` (2.3), `pairwise` (2.1), `q15mulr` (2.0), `relaxed_q15mulr` (1.8), `relaxed_minmax_f32` and `relaxed_minmax_f64` (1.3), `dot` (1.2) and `pminmax` (1.1). `nearest` also takes twice as long as in Wasmer. Blood has no operation for the instructions of the processor that these need, or, for `pminmax`, LLVM adds copies of registers that the source cannot prevent. [KPI.md](https://github.com/kazhiramatsu/wasm2blood/blob/kpi/KPI.md) gives the reason for each. We measure them again with each new release of Blood.

On ARM, the converter can test for equality at the end of a counting loop when the step is guaranteed to land on the bound. On [two Neoverse V3 runners](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52830550672), this cut the time for `relaxed_dot` from 0.48 to 0.40 ms, matching Wasmtime. It also cut the instruction count by 16.5%.

The measurements above are for ARM. For x64, translate with `--x64`. It selects different SIMD operations, keeps the original loop comparison and still produces a portable Blood package. The results depend on the processor.

- On an [AMD EPYC 9V74](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52804038959/job/163448585840), 47 of the 50 loops were within 5% of both runtimes or faster. The other three took longer than in Wasmtime. The time ratios were 2.84 for `nearest`, 2.06 for `relaxed_q15mulr` and 1.34 for `q15mulr`.
- On an [AMD EPYC 7763](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52835794763/job/163556680975), the same 47 met the limit. The ratios for the other three were 2.70, 2.10 and 1.37 respectively.
- On an [AMD EPYC 9V45](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52818441034/job/163497778810), 38 of 50 met that limit. In addition to those three, `mul_i64`, `abs_neg`, `popcnt`, `shift`, `extend`, `to_float`, `lanes_int`, `relaxed_swizzle` and `relaxed_to_int` exceeded it against at least one runtime.
- On an [Intel Xeon 6975P-C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52797109208/job/163424953076), 42 of 50 met the limit. In addition to the three on the 9V74, Wasmtime was more than 5% faster at `pairwise`, `pminmax`, `popcnt`, `abs_neg` and `splat`. On the 9V74 and 6975P-C, `store_lane` and `relaxed_to_int` took less time than in either runtime.
- On an [Intel Xeon Platinum 8573C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52852389348/job/163613016009), the same 42 loops met the limit. The `dot8` program took 1.04 times as long as in Wasmtime in that run.

After that run we changed how `--x64` computes dot products of signed bytes. A single 256-bit multiply-add can produce the sums for both halves of the input. On a [Xeon 6975P-C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52856524083/job/163627075739), the median time for `dot8` fell from 4.39 to 3.32 ms and the instruction count from 136.41 to 111.25 million. On an [EPYC 7763](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52856524083/job/163627076269) the median fell from 3.69 to 2.62 ms. We alternated the order over 11 pairs of runs. Each run timed the fastest of three calls, counted instructions for the whole process where available and checked the output hash.

For chains of `i64x2.mul`, `--x64` now keeps the two products in separate registers. On an [EPYC 9V45](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52882292101/job/163713710830), the median for `mul_i64` fell from 1.541 to 0.482 ms, compared with 0.555 ms in Wasmtime. On an [EPYC 9V74](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52882292101/job/163713711178) it fell from 1.118 to 0.563 ms, with Wasmtime at 0.535 ms. We rotated the order for 16 runs, taking the fastest of four calls per run. Callgrind counted 6.91 million instructions before and 4.36 million after for a single call including setup. Both versions matched the output hashes from Wasmer and Wasmtime.

For `f32x4.nearest` and `f64x2.nearest`, `--x64` now combines a rounded magnitude with just the input sign bit. This preserves negative zero. In 24 runs per version on a [Xeon 6975P-C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52906828397/job/163794528705), the median for the `nearest` loop fell from 0.980 to 0.889 ms and the process executed 42.53 million instructions, down from 46.62 million. The [ARM version](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52906828397/job/163794528300) kept the bit selection and took 1.203 ms and 37.33 million instructions for both versions.

## Translating and building

Translation alone took around 1% of wasm2go’s time or less on these inputs. wasm2blood leaves much of the optimization to the Blood compiler, so include compilation when estimating how long a build will take. The table shows translation plus compilation for zstd with only Go’s compiled standard library cached.

| | wasm2blood | wasm2go `-pure` | wasm2go default |
|---|---:|---:|---:|
| Time | 2.5 s | **1.3 s** | 3.3 s |
| Peak memory | about 280–360 MB | **about 140 MB** | about 155 MB |

**`-pure` is faster here, and both modes of wasm2go need less memory.** The Blood compiler takes about 240 MB even for an empty program, or about 145 MB once it has built another project. Most of the rest goes into a single huge function in zstd, as wasm2blood does not split functions. The default mode of wasm2go spends about 3 s on compiling for two CPU architectures while it translates, so building a package that has already been translated is quicker.

The converter indexes imported objects by their original module and field names. It checks both names and the type on a match. When writing the initial sizes, it scans the imports once per kind. The following [translation measurements](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52924905040/job/163853567350) use one thread on a Neoverse N2. Each pair compares medians over 21 runs in rotating order. The output files were identical.

| Input | Time (ms) | Instructions (millions) | Peak RSS (MB) |
|---|---:|---:|---:|
| Kotlin Compose from JetStream | 383.18 → 312.20 | 3,755.41 → 2,788.49 | 23.99 → 24.12 |
| 1,024 shared memories and 1,024 mutable globals, each imported twice | 13.04 → 6.56 | 163.82 → 45.97 | 5.37 → 5.51 |
| 2,048 tables interleaved with 2,048 mutable globals | 19.83 → 4.59 | 303.68 → 27.37 | 4.72 → 4.79 |

The index uses some extra memory. In a [separate comparison](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52926817621/job/163859804388), indexing 4,096 distinct exception tags reduced translation from 40.97 to 2.87 ms and from 743.57 to 13.52 million instructions. Peak RSS rose from 4.45 to 4.53 MB. With 16 tags the difference in time was under 0.02 ms.

### Keeping the top operand in an accumulator

The [translator](how-it-works.md#lowering-expressions) can pass the result of one instruction directly to the next while reading Wasm. In a [comparison on Linux ARM64](https://github.com/kazhiramatsu/blood-tsrs/actions/runs/53132757924/job/164532774068), both converters ran on the same logical CPU with `-j 1`. The table gives medians over 36 runs each, alternating the order after two warmups.

| Input | Time (ms) | Instructions (millions) | Peak RSS (MB) |
|---|---:|---:|---:|
| SQLite | 30.79 → 29.63 | 242.43 → 234.42 | 6.24 → 6.24 |
| esbuild | 457.35 → 441.17 | 4,453.31 → 4,367.04 | 39.01 → 39.01 |

The [same comparison](https://github.com/kazhiramatsu/blood-tsrs/actions/runs/53132757924) checked the old and new converters on 10,272 modules per CPU on ARM64 and x64. The generated files, error messages and exit codes matched. This optimization reduces translation time and leaves the generated program unchanged.
