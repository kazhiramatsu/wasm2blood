# KPIs (146dda6)

| Kind | KPI | Limit | Before | Now | Verdict |
|---|---|---|---|---|---|
| record | Workloads | at least 8 | 8 | 8 | — |
| record | Processor of the host | at least 0 | 3401 | 3401 | — |
| **must** | Wrong results | at most 0 | 0 | 0 | ✅ |
| **must** | Run time vs wasm2go (worst) | below 1 | 0.82 | 0.82 | ✅ |
| **must** | Peak memory at run time vs wasm2go (worst) | below 1 | 0.93 | 0.93 | ✅ |
| **must** | Translation time vs wasm2go (worst) | below 1 | 0.01 | 0.01 | ✅ |
| **must** | Peak memory of translation vs wasm2go (worst) | below 1 | 0.09 | 0.09 | ✅ |
| record | Translate + build time vs wasm2go | below 1 | 2.07 | 2.12 | — |
| record | Peak memory of translate + build vs wasm2go | below 1 | 2.36 | 2.34 | — |
| **must** | Memory growth over repetitions | at most 0 | 0 | 0 | ✅ |
| goal | Run time vs wasm2go (mean) | at most 0.80 | 0.69 | 0.69 | ✅ |
| goal | Peak memory at run time vs wasm2go (mean) | at most 0.70 | 0.61 | 0.62 | ✅ |
| goal | Instructions vs wasm2go (worst) | at most 1 | 0.96 | 0.96 | ✅ |
| goal | Instructions vs wasm2go (mean) | at most 0.80 | 0.66 | 0.66 | ✅ |
| **must** | Run time vs wasm2go default (worst) | below 1 | 0.80 | 0.80 | ✅ |
| **must** | Peak memory at run time vs wasm2go default (worst) | below 1 | 0.92 | 0.92 | ✅ |
| **must** | Translation time vs wasm2go default (worst) | below 1 | 0.00 | 0.00 | ✅ |
| **must** | Peak memory of translation vs wasm2go default (worst) | below 1 | 0.02 | 0.02 | ✅ |
| record | Translate + build time vs wasm2go default | below 1 | 0.82 | 0.85 | — |
| record | Peak memory of translate + build vs wasm2go default | below 1 | 2.22 | 2.17 | — |
| goal | Run time vs wasm2go default (mean) | at most 0.80 | 0.65 | 0.65 | ✅ |
| goal | Instructions vs wasm2go default (mean) | at most 0.80 | 0.64 | 0.64 | ✅ |
| goal | Run time vs WAVM (mean) | at most 1 | 0.90 | 0.90 | ✅ |
| goal | Run time vs WAVM (worst) | at most 1 | 1.00 | 1.00 | ✅ |
| goal | Instructions vs WAVM (mean) | at most 1 | 0.91 | 0.91 | ✅ |
| goal | Run time vs Wasmer (mean) | at most 0.90 | — | 0.84 | ✅ |
| goal | Run time vs Wasmer (worst) | at most 1 | — | 0.98 | ✅ |
| goal | Instructions vs Wasmer (mean) | at most 0.90 | — | 0.84 | ✅ |
| goal | Run time vs Wasmtime (mean) | at most 0.80 | — | 0.74 | ✅ |
| goal | Run time vs Wasmtime (worst) | at most 1 | — | 0.94 | ✅ |
| goal | Instructions vs Wasmtime (mean) | at most 0.80 | — | 0.73 | ✅ |
| record | Run time vs native (mean) | at most 1 | 1.00 | 1.00 | — |
| goal | Default arena vs original malloc | at most 0.90 | 0.90 | 0.90 | ⚠️ not reached yet |
| goal | --fast vs default | at most 0.95 | 0.98 | 0.98 | ⚠️ not reached yet |
| goal | Heap size vs original malloc (worst) | at most 1.50 | 1.45 | 1.45 | ✅ |
| goal | Physical memory per instance (KB) | at most 64 | 3.22 | 3.32 | ✅ |
| goal | Functions translated (%) | at least 100 | 100 | 100 | ✅ |
| goal | Source growth (worst, factor) | at most 8 | 5.49 | 5.49 | ✅ |
| goal | Allocations in the translator (per function) | at most 0.50 | 0.28 | 0.28 | ✅ |
| **must** | Official spec tests failed | at most 0 | 0 | 0 | ✅ |
| record | Official spec tests covered (%) | at least 100 | 85.59 | 85.59 | — |
| **must** | Differences from wasmtime in fuzzing | at most 0 | 0 | 0 | ✅ |
| **must** | Out-of-bounds accesses that trap with `--strict` (%) | at least 100 | 100 | 100 | ✅ |
| record | Run time with `--strict` vs default | at most 1 | 1.57 | 1.56 | — |

## Details

**Compared with wasm2go -pure** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 82.8 / 144.6 / **0.57** | 4.0 / 7.2 / **0.55** | 1051.8 / 1505.1 / **0.70** |
| run md5 | 48.5 / 60.8 / **0.80** | 3.9 / 7.5 / **0.52** | 336.2 / 349.6 / **0.96** |
| run crc32 | 13.9 / 21.3 / **0.65** | 4.0 / 7.3 / **0.55** | 142.6 / 285.6 / **0.50** |
| run blake3 | 46.4 / 56.6 / **0.82** | 4.0 / 7.7 / **0.51** | 533.6 / 638.9 / **0.84** |
| run zstd | 34.8 / 54.5 / **0.64** | 53.5 / 57.4 / **0.93** | 384.6 / 733.2 / **0.52** |
| run json | 84.8 / 120.8 / **0.70** | 42.4 / 51.2 / **0.83** | 955.5 / 1526.5 / **0.63** |
| run json_small | 90.6 / 146.7 / **0.62** | 4.0 / 7.1 / **0.56** | 1169.8 / 2020.3 / **0.58** |
| run sqlite | 94.1 / 127.3 / **0.74** | 7.4 / 11.7 / **0.63** | 990.3 / 1445.0 / **0.69** |
| translate zstd | 3.7 / 410.4 / **0.01** | 3.4 / 37.4 / **0.09** | 12.8 / 4291.2 / **0.00** |
| translate cjson | 3.4 / 569.1 / **0.01** | 3.1 / 52.6 / **0.06** | 9.9 / 6077.7 / **0.00** |
| translate sqlite | 10.3 / 6275.9 / **0.00** | 8.0 / 400.8 / **0.02** | 178.2 / 68589.0 / **0.00** |
| translate + build zstd | 2798.9 / 1317.6 / **2.12** | 339.5 / 145.1 / **2.34** | — |

**Compared with wasm2go default** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 82.8 / 145.0 / **0.57** | 4.0 / 8.2 / **0.49** | 1051.8 / 1507.8 / **0.70** |
| run md5 | 48.5 / 60.8 / **0.80** | 3.9 / 8.2 / **0.48** | 336.2 / 349.6 / **0.96** |
| run crc32 | 13.9 / 21.2 / **0.65** | 4.0 / 8.2 / **0.48** | 142.6 / 285.6 / **0.50** |
| run blake3 | 46.4 / 57.6 / **0.80** | 4.0 / 8.2 / **0.49** | 533.6 / 646.7 / **0.83** |
| run zstd | 34.8 / 55.8 / **0.62** | 53.5 / 58.2 / **0.92** | 384.6 / 740.5 / **0.52** |
| run json | 84.8 / 138.3 / **0.61** | 42.4 / 52.0 / **0.81** | 955.5 / 1633.7 / **0.58** |
| run json_small | 90.6 / 162.6 / **0.56** | 4.0 / 8.2 / **0.48** | 1169.8 / 2137.9 / **0.55** |
| run sqlite | 94.1 / 143.4 / **0.66** | 7.4 / 11.6 / **0.64** | 990.3 / 1538.9 / **0.64** |
| translate zstd | 3.7 / 2924.1 / **0.00** | 3.4 / 156.4 / **0.02** | 12.8 / 31141.3 / **0.00** |
| translate cjson | 3.4 / 8273.4 / **0.00** | 3.1 / 398.8 / **0.01** | 9.9 / 98424.9 / **0.00** |
| translate sqlite | 10.3 / 45317.8 / **0.00** | 8.0 / 1544.6 / **0.01** | 178.2 / 572857.5 / **0.00** |
| translate + build zstd | 2798.9 / 3282.1 / **0.85** | 339.5 / 156.8 / **2.17** | — |

| Run | Time, ms (blood / WAVM / Wasmer / Wasmtime / native) | Million instructions (blood / WAVM / Wasmer / Wasmtime / native) | Peak, MB (blood / WAVM / Wasmer / Wasmtime / native) |
|---|---|---|---|
| sha256 | 82.8 / 96.9 / 86.2 / 137.2 / 84.1 | 1051.8 / 1044.1 / 1081.5 / 1432.2 / 1007.7 | 4.0 / 45.5 / 17.8 / 17.0 / 3.0 |
| md5 | 48.5 / 48.7 / 68.1 / 61.3 / 48.4 | 336.2 / 335.9 / 340.8 / 349.1 / 319.9 | 3.9 / 45.5 / 17.7 / 17.1 / 3.0 |
| crc32 | 13.9 / 14.3 / 16.1 / 16.6 / 14.9 | 142.6 / 156.5 / 202.8 / 278.2 / 151.0 | 4.0 / 45.5 / 17.8 / 17.0 / 3.0 |
| blake3 | 46.4 / 48.5 / 47.5 / 49.6 / 45.4 | 533.6 / 551.2 / 535.4 / 578.8 / 522.0 | 4.0 / 42.9 / 17.8 / 17.0 / 3.0 |
| zstd | 34.8 / 38.1 / 44.2 / 44.3 / 26.0 | 384.6 / 419.2 / 524.6 / 538.1 / 262.5 | 53.5 / 93.7 / 61.1 / 60.2 / 44.5 |
| json | 84.8 / 97.7 / 97.5 / 120.4 / 108.9 | 955.5 / 1123.2 / 1143.0 / 1414.8 / 1030.8 | 42.4 / 90.3 / 61.8 / 60.6 / 51.6 |
| json_small | 90.6 / 121.0 / 132.1 / 146.5 / 88.8 | 1169.8 / 1583.6 / 1699.0 / 1901.9 / 1216.7 | 4.0 / 46.5 / 18.4 / 17.2 / 3.0 |
| sqlite | 94.1 / 98.0 / 103.1 / 126.7 / — | 990.3 / 1036.8 / 1094.6 / 1266.5 / — | 7.4 / 81.3 / 33.0 / 22.5 / — |

**The converter in Blood and the one in Rust**, by number of threads (time, ms / peak, MB / million instructions)

| Module | Converter | 1 | 2 | 4 |
|---|---|---|---|---|
| sqlite | Blood | 24.4 / 5.2 / 176.8 | 14.7 / 6.4 / 177.7 | 10.5 / 8.0 / 178.2 |
| sqlite | Rust | 30.0 / 26.7 / 224.8 | 19.3 / 30.3 / 225.1 | 16.2 / 38.9 / 225.3 |
| esbuild | Blood | 360.1 / 34.4 / 3537.0 | 199.4 / 40.3 / 3539.3 | 122.5 / 45.3 / 3540.8 |
| esbuild | Rust | 414.6 / 89.4 / 4491.5 | 249.3 / 107.7 / 4492.1 | 168.3 / 138.3 / 4493.1 |

## How it is measured

| ID | KPI | How it is measured |
|---|---|---|
| `workloads` | Workloads | Number of workloads that the run-time KPIs cover. When it changes, those are not compared with the previous commit |
| `host` | Processor of the host | The part number that Linux reports. GitHub's hosts differ in speed, and not every engine by as much, so times are compared with the latest earlier commit measured on the same processor |
| `correct` | Wrong results | How often the answer of any workload differs from wasm2go or between allocators, plus the corruption that heap_stress finds |
| `run.time.worst` | Run time vs wasm2go (worst) | Worst time ratio among the 8 workloads |
| `run.memory.worst` | Peak memory at run time vs wasm2go (worst) | Worst ratio of the maximum RSS of processes that run the same workload |
| `convert.time.worst` | Translation time vs wasm2go (worst) | Worst ratio of the time to translate zstd, cJSON and SQLite |
| `convert.memory.worst` | Peak memory of translation vs wasm2go (worst) | Worst ratio of the maximum RSS during the same translations |
| `whole.time` | Translate + build time vs wasm2go | Ratio of the time until a small program that uses zstd is finished, starting with empty caches. Blood needs about 40% of this even for an empty program |
| `whole.memory` | Peak memory of translate + build vs wasm2go | Ratio of the maximum RSS of the steps above. On a clean machine, Blood needs about 240 MB for an empty program alone |
| `heap.leak` | Memory growth over repetitions | Difference in linear memory between the 2nd and the 12th round of JSON processing (pages) |
| `run.time.mean` | Run time vs wasm2go (mean) | Geometric mean of the time ratios of the 8 workloads |
| `run.memory.mean` | Peak memory at run time vs wasm2go (mean) | Geometric mean of the ratios of maximum RSS |
| `run.count.worst` | Instructions vs wasm2go (worst) | Worst ratio of CPU instructions executed when the same Wasm function is called with the same input |
| `run.count.mean` | Instructions vs wasm2go (mean) | Geometric mean of the instruction ratios |
| `goasm.time.worst` | Run time vs wasm2go default (worst) | Ratio to wasm2go without `-pure`, the mode that writes the output of the Go compiler as assembly during translation |
| `goasm.memory.worst` | Peak memory at run time vs wasm2go default (worst) | Worst ratio of maximum RSS |
| `goasm.convert.time.worst` | Translation time vs wasm2go default (worst) | Worst ratio of the time to translate zstd, cJSON and SQLite, including the Go compiler that wasm2go calls |
| `goasm.convert.memory.worst` | Peak memory of translation vs wasm2go default (worst) | Worst ratio of the maximum RSS during the same translations |
| `goasm.whole.time` | Translate + build time vs wasm2go default | Ratio to the steps of `whole.time` in the default mode |
| `goasm.whole.memory` | Peak memory of translate + build vs wasm2go default | Ratio of the maximum RSS of the steps above |
| `goasm.time.mean` | Run time vs wasm2go default (mean) | Geometric mean of the time ratios of the 8 workloads |
| `goasm.count.mean` | Instructions vs wasm2go default (mean) | Geometric mean of the instruction ratios |
| `wavm.time.mean` | Run time vs WAVM (mean) | Geometric mean of the ratios to the time that WAVM needs for the same Wasm. WAVM compiles ahead of time, and only execution is measured |
| `wavm.time.worst` | Run time vs WAVM (worst) | Worst time ratio among the 8 workloads |
| `wavm.count.mean` | Instructions vs WAVM (mean) | Geometric mean of the instruction ratios for the same work |
| `wasmer.time.mean` | Run time vs Wasmer (mean) | Geometric mean of the ratios to the time that Wasmer needs for the same Wasm, compiled ahead of time with LLVM, its best compiler. Only execution is measured |
| `wasmer.time.worst` | Run time vs Wasmer (worst) | Worst time ratio among the 8 workloads |
| `wasmer.count.mean` | Instructions vs Wasmer (mean) | Geometric mean of the instruction ratios for the same work |
| `wasmtime.time.mean` | Run time vs Wasmtime (mean) | Geometric mean of the ratios to the time that Wasmtime needs for the same Wasm, compiled ahead of time with its default settings. Only execution is measured |
| `wasmtime.time.worst` | Run time vs Wasmtime (worst) | Worst time ratio among the 8 workloads |
| `wasmtime.count.mean` | Instructions vs Wasmtime (mean) | Geometric mean of the instruction ratios for the same work |
| `native.time.mean` | Run time vs native (mean) | Ratio to the same C source built directly with `clang -O3` (without SQLite). Shows how much room is left |
| `alloc.default` | Default arena vs original malloc | Time ratio for cJSON (geometric mean of one 6 MB document and 20,000 documents of 1 KB) |
| `alloc.fast` | --fast vs default | As above. Close to 1, --fast is not worth its risks |
| `heap.worst` | Heap size vs original malloc (worst) | Ratio of the largest number of linear memory pages in four patterns: random, with long-lived blocks, changing sizes, JSON |
| `instance.kb` | Physical memory per instance (KB) | Growth of the RSS per instance from 1024 to 3072 zstd instances |
| `convert.covered` | Functions translated (%) | Of all functions in esbuild 0.28.2 |
| `convert.growth` | Source growth (worst, factor) | Generated code ÷ Wasm, for zstd, cJSON, SQLite and esbuild |
| `convert.allocations` | Allocations in the translator (per function) | Heap allocations while translating esbuild on one thread ÷ number of functions |
| `spec` | Official spec tests failed | Assertions of the official WebAssembly 2.0 tests (without SIMD) with an unexpected result, in total for `--strict`, no options, `--restructure` and `--state-machines`. Does not count where the default differs from the specification on purpose (out-of-bounds accesses and signaling NaN) |
| `spec.coverage` | Official spec tests covered (%) | Share of all assertions that ran and passed (`--strict`). The others need unsupported features, link modules or test the text format |
| `fuzz` | Differences from wasmtime in fuzzing | Calls the functions of 240 random modules, a third of them from wasm-smith, and counts differences from wasmtime in results, traps and the whole memory. Total for the same four modes as the spec tests. The modules change with every commit |
| `strict` | Out-of-bounds accesses that trap with `--strict` (%) | Share of the out-of-bounds memory accesses in the official spec tests that trapped |
| `strict.time` | Run time with `--strict` vs default | Time ratio for zstd and cJSON with a 6 MB document (geometric mean) |
