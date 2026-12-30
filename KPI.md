# KPIs (c920484)

| Kind | KPI | Limit | Before | Now | Verdict |
|---|---|---|---|---|---|
| record | Workloads | at least 8 | 8 | 8 | — |
| record | Processor of the host | at least 0 | 3401 | 3401 | — |
| **must** | Wrong results | at most 0 | 0 | 0 | ✅ |
| **must** | Run time vs wasm2go (worst) | below 1 | 0.82 | 0.82 | ✅ |
| **must** | Peak memory at run time vs wasm2go (worst) | below 1 | 0.93 | 0.93 | ✅ |
| **must** | Translation time vs wasm2go (worst) | below 1 | 0.01 | 0.01 | ✅ |
| **must** | Peak memory of translation vs wasm2go (worst) | below 1 | 0.09 | 0.09 | ✅ |
| record | Translate + build time vs wasm2go | below 1 | 2.12 | 2.07 | — |
| record | Peak memory of translate + build vs wasm2go | below 1 | 2.34 | 2.00 | — |
| **must** | Memory growth over repetitions | at most 0 | 0 | 0 | ✅ |
| goal | Run time vs wasm2go (mean) | at most 0.80 | 0.69 | 0.69 | ✅ |
| goal | Peak memory at run time vs wasm2go (mean) | at most 0.70 | 0.62 | 0.63 | ✅ |
| goal | Instructions vs wasm2go (worst) | at most 1 | 0.96 | 0.96 | ✅ |
| goal | Instructions vs wasm2go (mean) | at most 0.80 | 0.66 | 0.66 | ✅ |
| **must** | Run time vs wasm2go default (worst) | below 1 | 0.80 | 0.80 | ✅ |
| **must** | Peak memory at run time vs wasm2go default (worst) | below 1 | 0.92 | 0.92 | ✅ |
| **must** | Translation time vs wasm2go default (worst) | below 1 | 0.00 | 0.00 | ✅ |
| **must** | Peak memory of translation vs wasm2go default (worst) | below 1 | 0.02 | 0.02 | ✅ |
| record | Translate + build time vs wasm2go default | below 1 | 0.85 | 0.83 | — |
| record | Peak memory of translate + build vs wasm2go default | below 1 | 2.17 | 1.94 | — |
| goal | Run time vs wasm2go default (mean) | at most 0.80 | 0.65 | 0.65 | ✅ |
| goal | Instructions vs wasm2go default (mean) | at most 0.80 | 0.64 | 0.64 | ✅ |
| goal | Run time vs WAVM (mean) | at most 1 | 0.91 | 0.90 | ✅ |
| goal | Run time vs WAVM (worst) | at most 1 | 1.00 | 1.00 | ✅ |
| goal | Instructions vs WAVM (mean) | at most 1 | 0.91 | 0.91 | ✅ |
| goal | Run time vs Wasmer (mean) | at most 0.90 | 0.84 | 0.84 | ✅ |
| goal | Run time vs Wasmer (worst) | at most 1 | 0.98 | 0.98 | ✅ |
| goal | Instructions vs Wasmer (mean) | at most 0.90 | 0.84 | 0.84 | ✅ |
| goal | Run time vs Wasmtime (mean) | at most 0.80 | 0.74 | 0.74 | ✅ |
| goal | Run time vs Wasmtime (worst) | at most 1 | 0.94 | 0.93 | ✅ |
| goal | Instructions vs Wasmtime (mean) | at most 0.80 | 0.73 | 0.73 | ✅ |
| record | Run time vs native (mean) | at most 1 | 1.00 | 1.01 | — |
| goal | Default arena vs original malloc | at most 0.90 | 0.90 | 0.90 | ⚠️ not reached yet |
| goal | --fast vs default | at most 0.95 | 0.98 | 0.98 | ⚠️ not reached yet |
| goal | Heap size vs original malloc (worst) | at most 1.50 | 1.45 | 1.45 | ✅ |
| goal | Physical memory per instance (KB) | at most 64 | 3.32 | 3.28 | ✅ |
| goal | Functions translated (%) | at least 100 | 100 | 100 | ✅ |
| goal | Source growth (worst, factor) | at most 8 | 5.49 | 5.49 | ✅ |
| goal | Allocations in the translator (per function) | at most 0.50 | 0.28 | 0.26 | ✅ |
| **must** | Official spec tests failed | at most 0 | 0 | 0 | ✅ |
| record | Official spec tests covered (%) | at least 100 | 85.59 | 85.57 | — |
| **must** | Differences from wasmtime in fuzzing | at most 0 | 0 | 0 | ✅ |
| **must** | Out-of-bounds accesses that trap with `--strict` (%) | at least 100 | 100 | 100 | ✅ |
| record | Run time with `--strict` vs default | at most 1 | 1.56 | 1.57 | — |

## Details

**Compared with wasm2go -pure** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 82.8 / 144.6 / **0.57** | 3.9 / 7.0 / **0.56** | 1051.8 / 1505.1 / **0.70** |
| run md5 | 48.5 / 60.8 / **0.80** | 3.9 / 7.5 / **0.53** | 336.2 / 349.6 / **0.96** |
| run crc32 | 13.9 / 21.3 / **0.65** | 3.9 / 7.3 / **0.54** | 142.6 / 285.6 / **0.50** |
| run blake3 | 46.4 / 56.6 / **0.82** | 4.1 / 7.5 / **0.54** | 533.6 / 638.9 / **0.84** |
| run zstd | 34.3 / 53.8 / **0.64** | 53.5 / 57.5 / **0.93** | 384.6 / 733.2 / **0.52** |
| run json | 84.8 / 120.9 / **0.70** | 42.4 / 51.2 / **0.83** | 955.5 / 1528.4 / **0.63** |
| run json_small | 90.5 / 146.8 / **0.62** | 4.1 / 7.2 / **0.56** | 1169.8 / 2020.3 / **0.58** |
| run sqlite | 93.6 / 126.6 / **0.74** | 7.4 / 11.5 / **0.64** | 990.3 / 1445.0 / **0.69** |
| translate zstd | 3.4 / 407.4 / **0.01** | 3.4 / 36.4 / **0.09** | 12.8 / 4268.0 / **0.00** |
| translate cjson | 3.1 / 559.0 / **0.01** | 3.1 / 52.1 / **0.06** | 9.8 / 6073.7 / **0.00** |
| translate sqlite | 10.4 / 6196.5 / **0.00** | 8.2 / 414.0 / **0.02** | 178.2 / 68988.2 / **0.00** |
| translate + build zstd | 2636.3 / 1273.2 / **2.07** | 289.6 / 144.6 / **2.00** | — |

**Compared with wasm2go default** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 82.8 / 145.0 / **0.57** | 3.9 / 8.0 / **0.49** | 1051.8 / 1507.7 / **0.70** |
| run md5 | 48.5 / 60.8 / **0.80** | 3.9 / 8.2 / **0.48** | 336.2 / 349.6 / **0.96** |
| run crc32 | 13.9 / 21.3 / **0.65** | 3.9 / 8.3 / **0.47** | 142.6 / 285.6 / **0.50** |
| run blake3 | 46.4 / 57.7 / **0.80** | 4.1 / 8.2 / **0.50** | 533.6 / 646.8 / **0.83** |
| run zstd | 34.3 / 54.6 / **0.63** | 53.5 / 58.1 / **0.92** | 384.6 / 740.5 / **0.52** |
| run json | 84.8 / 138.2 / **0.61** | 42.4 / 51.9 / **0.82** | 955.5 / 1633.4 / **0.58** |
| run json_small | 90.5 / 162.5 / **0.56** | 4.1 / 8.0 / **0.51** | 1169.8 / 2137.8 / **0.55** |
| run sqlite | 93.6 / 143.3 / **0.65** | 7.4 / 11.6 / **0.64** | 990.3 / 1538.9 / **0.64** |
| translate zstd | 3.4 / 2867.0 / **0.00** | 3.4 / 149.4 / **0.02** | 12.8 / 31146.0 / **0.00** |
| translate cjson | 3.1 / 8061.6 / **0.00** | 3.1 / 395.5 / **0.01** | 9.8 / 97376.4 / **0.00** |
| translate sqlite | 10.4 / 44437.2 / **0.00** | 8.2 / 1516.7 / **0.01** | 178.2 / 570302.4 / **0.00** |
| translate + build zstd | 2636.3 / 3176.8 / **0.83** | 289.6 / 149.3 / **1.94** | — |

| Run | Time, ms (blood / WAVM / Wasmer / Wasmtime / native) | Million instructions (blood / WAVM / Wasmer / Wasmtime / native) | Peak, MB (blood / WAVM / Wasmer / Wasmtime / native) |
|---|---|---|---|
| sha256 | 82.8 / 96.9 / 86.2 / 137.2 / 84.1 | 1051.8 / 1044.1 / 1081.5 / 1432.2 / 1007.7 | 3.9 / 45.5 / 17.8 / 16.9 / 1.3 |
| md5 | 48.5 / 48.7 / 68.1 / 61.3 / 48.4 | 336.2 / 335.8 / 340.8 / 349.1 / 319.9 | 3.9 / 45.5 / 17.8 / 17.1 / 1.3 |
| crc32 | 13.9 / 14.3 / 16.1 / 16.6 / 14.9 | 142.6 / 156.5 / 202.8 / 278.2 / 151.0 | 3.9 / 45.5 / 17.8 / 16.8 / 1.3 |
| blake3 | 46.4 / 48.6 / 47.5 / 49.6 / 45.4 | 533.6 / 551.3 / 535.4 / 578.8 / 522.0 | 4.1 / 42.9 / 17.8 / 17.1 / 1.3 |
| zstd | 34.3 / 37.6 / 43.5 / 44.0 / 23.4 | 384.6 / 419.1 / 524.6 / 538.1 / 245.0 | 53.5 / 93.6 / 61.1 / 60.2 / 43.1 |
| json | 84.8 / 97.8 / 97.5 / 120.3 / 107.3 | 955.5 / 1123.2 / 1143.0 / 1414.8 / 1030.8 | 42.4 / 90.2 / 61.8 / 60.5 / 51.6 |
| json_small | 90.5 / 121.0 / 132.2 / 146.1 / 88.9 | 1169.8 / 1583.6 / 1699.0 / 1901.9 / 1216.7 | 4.1 / 46.5 / 18.4 / 17.0 / 1.4 |
| sqlite | 93.6 / 97.4 / 102.4 / 126.1 / — | 990.3 / 1036.9 / 1094.6 / 1266.5 / — | 7.4 / 81.2 / 32.9 / 22.5 / — |

**The converter**, by number of threads (time, ms / peak, MB / million instructions)

| Module | 1 | 2 | 4 |
|---|---|---|---|
| sqlite | 24.5 / 5.2 / 176.7 | 14.3 / 6.5 / 177.6 | 10.2 / 7.8 / 178.1 |
| esbuild | 364.5 / 34.4 / 3536.9 | 198.2 / 40.6 / 3539.3 | 121.9 / 44.9 / 3540.7 |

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
