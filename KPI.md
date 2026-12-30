# KPIs (dde1622)

| Kind | KPI | Limit | Before | Now | Verdict |
|---|---|---|---|---|---|
| record | Workloads | at least 8 | 8 | 8 | — |
| record | Processor of the host | at least 0 | 3460 | 3460 | — |
| **must** | Wrong results | at most 0 | 0 | 0 | ✅ |
| **must** | Run time vs wasm2go (worst) | below 1 | 0.82 | 0.83 | ✅ |
| **must** | Peak memory at run time vs wasm2go (worst) | below 1 | 0.92 | 0.93 | ✅ |
| **must** | Translation time vs wasm2go (worst) | below 1 | 0.01 | 0.01 | ✅ |
| **must** | Peak memory of translation vs wasm2go (worst) | below 1 | 0.09 | 0.09 | ✅ |
| record | Translate + build time vs wasm2go | below 1 | 1.83 | 2.00 | — |
| record | Peak memory of translate + build vs wasm2go | below 1 | 1.97 | 1.86 | — |
| **must** | Memory growth over repetitions | at most 0 | 0 | 0 | ✅ |
| goal | Run time vs wasm2go (mean) | at most 0.80 | 0.77 | 0.77 | ✅ |
| goal | Peak memory at run time vs wasm2go (mean) | at most 0.70 | 0.60 | 0.61 | ✅ |
| goal | Instructions vs wasm2go (worst) | at most 1 | 0.96 | 0.96 | ✅ |
| goal | Instructions vs wasm2go (mean) | at most 0.80 | 0.67 | 0.67 | ✅ |
| **must** | Run time vs wasm2go default (worst) | below 1 | 0.83 | 0.81 | ✅ |
| **must** | Peak memory at run time vs wasm2go default (worst) | below 1 | 0.92 | 0.92 | ✅ |
| **must** | Translation time vs wasm2go default (worst) | below 1 | 0.00 | 0.00 | ✅ |
| **must** | Peak memory of translation vs wasm2go default (worst) | below 1 | 0.02 | 0.02 | ✅ |
| record | Translate + build time vs wasm2go default | below 1 | 0.72 | 0.79 | — |
| record | Peak memory of translate + build vs wasm2go default | below 1 | 1.84 | 1.80 | — |
| goal | Run time vs wasm2go default (mean) | at most 0.80 | 0.72 | 0.72 | ✅ |
| goal | Instructions vs wasm2go default (mean) | at most 0.80 | 0.66 | 0.65 | ✅ |
| goal | Run time vs WAVM (mean) | at most 1 | 0.95 | 0.95 | ✅ |
| goal | Run time vs WAVM (worst) | at most 1 | 1.02 | 1.02 | ⚠️ not reached yet |
| goal | Instructions vs WAVM (mean) | at most 1 | 0.93 | 0.93 | ✅ |
| record | Run time vs native (mean) | at most 1 | 1.02 | 1.02 | — |
| goal | Default arena vs original malloc | at most 0.90 | 0.93 | 0.91 | ⚠️ not reached yet |
| goal | --fast vs default | at most 0.95 | 0.96 | 0.98 | ⚠️ not reached yet |
| goal | Heap size vs original malloc (worst) | at most 1.50 | 1.45 | 1.45 | ✅ |
| goal | Physical memory per instance (KB) | at most 64 | 3.30 | 3.30 | ✅ |
| goal | Functions translated (%) | at least 100 | 100 | 100 | ✅ |
| goal | Source growth (worst, factor) | at most 8 | 5.74 | 5.47 | ✅ |
| goal | Allocations in the translator (per function) | at most 0.50 | 0.28 | 0.28 | ✅ |
| **must** | Official spec tests failed | at most 0 | 0 | 0 | ✅ |
| record | Official spec tests covered (%) | at least 100 | 85.59 | 85.59 | — |
| **must** | Differences from wasmtime in fuzzing | at most 0 | 0 | 0 | ✅ |
| **must** | Out-of-bounds accesses that trap with `--strict` (%) | at least 100 | 100 | 100 | ✅ |
| record | Run time with `--strict` vs default | at most 1 | 1.50 | 1.57 | — |

## Details

**Compared with wasm2go -pure** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 71.8 / 112.1 / **0.64** | 3.9 / 7.3 / **0.53** | 1051.8 / 1505.2 / **0.70** |
| run md5 | 52.2 / 64.7 / **0.81** | 3.9 / 7.4 / **0.53** | 336.2 / 349.6 / **0.96** |
| run crc32 | 14.8 / 18.2 / **0.81** | 3.9 / 7.5 / **0.51** | 142.6 / 285.6 / **0.50** |
| run blake3 | 38.0 / 47.1 / **0.81** | 3.9 / 7.5 / **0.52** | 536.6 / 638.9 / **0.84** |
| run zstd | 27.9 / 35.1 / **0.79** | 53.4 / 57.5 / **0.93** | 387.1 / 733.2 / **0.53** |
| run json | 68.6 / 89.5 / **0.77** | 42.4 / 51.3 / **0.83** | 987.4 / 1528.4 / **0.65** |
| run json_small | 71.2 / 98.2 / **0.73** | 3.9 / 7.2 / **0.53** | 1234.9 / 2020.3 / **0.61** |
| run sqlite | 72.5 / 87.8 / **0.83** | 7.3 / 11.7 / **0.62** | 1009.8 / 1445.0 / **0.70** |
| translate zstd | 2.8 / 312.6 / **0.01** | 3.4 / 36.9 / **0.09** | 15.0 / 4275.2 / **0.00** |
| translate cjson | 2.4 / 431.9 / **0.01** | 3.1 / 52.2 / **0.06** | 11.5 / 6085.4 / **0.00** |
| translate sqlite | 8.4 / 4806.4 / **0.00** | 7.7 / 404.6 / **0.02** | 205.5 / 68464.8 / **0.00** |
| translate + build zstd | 1826.2 / 911.0 / **2.00** | 284.6 / 153.4 / **1.86** | — |

**Compared with wasm2go default** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 71.8 / 113.0 / **0.64** | 3.9 / 8.2 / **0.48** | 1051.8 / 1507.7 / **0.70** |
| run md5 | 52.2 / 64.7 / **0.81** | 3.9 / 8.2 / **0.47** | 336.2 / 349.6 / **0.96** |
| run crc32 | 14.8 / 18.2 / **0.81** | 3.9 / 8.3 / **0.46** | 142.6 / 285.6 / **0.50** |
| run blake3 | 38.0 / 48.2 / **0.79** | 3.9 / 8.2 / **0.48** | 536.6 / 646.7 / **0.83** |
| run zstd | 27.9 / 35.7 / **0.78** | 53.4 / 58.2 / **0.92** | 387.1 / 740.5 / **0.52** |
| run json | 68.6 / 108.3 / **0.63** | 42.4 / 51.9 / **0.82** | 987.4 / 1633.7 / **0.60** |
| run json_small | 71.2 / 115.3 / **0.62** | 3.9 / 8.2 / **0.47** | 1234.9 / 2137.8 / **0.58** |
| run sqlite | 72.5 / 104.8 / **0.69** | 7.3 / 11.5 / **0.64** | 1009.8 / 1538.9 / **0.66** |
| translate zstd | 2.8 / 2060.1 / **0.00** | 3.4 / 156.0 / **0.02** | 15.0 / 31154.4 / **0.00** |
| translate cjson | 2.4 / 6018.2 / **0.00** | 3.1 / 405.8 / **0.01** | 11.5 / 99915.8 / **0.00** |
| translate sqlite | 8.4 / 33257.4 / **0.00** | 7.7 / 1598.7 / **0.00** | 205.5 / 575503.3 / **0.00** |
| translate + build zstd | 1826.2 / 2303.9 / **0.79** | 284.6 / 157.7 / **1.80** | — |

| Run | Time, ms (blood / WAVM / native) | Million instructions (blood / WAVM / native) | Peak, MB (blood / WAVM / native) |
|---|---|---|---|
| sha256 | 71.8 / 70.7 / 72.7 | 1051.8 / 1038.9 / 1007.7 | 3.9 / 45.7 / 3.1 |
| md5 | 52.2 / 52.2 / 51.7 | 336.2 / 336.4 / 319.9 | 3.9 / 45.7 / 3.1 |
| crc32 | 14.8 / 14.6 / 16.6 | 142.6 / 156.5 / 151.0 | 3.9 / 45.6 / 3.1 |
| blake3 | 38.0 / 37.1 / 37.6 | 536.6 / 550.1 / 522.0 | 3.9 / 45.6 / 3.1 |
| zstd | 27.9 / 29.6 / 21.3 | 387.1 / 417.2 / 262.5 | 53.4 / 93.8 / 44.5 |
| json | 68.6 / 78.2 / 81.0 | 987.4 / 1123.8 / 1030.8 | 42.4 / 90.4 / 51.6 |
| json_small | 71.2 / 93.2 / 62.9 | 1234.9 / 1583.9 / 1216.7 | 3.9 / 46.5 / 3.1 |
| sqlite | 72.5 / 70.8 / — | 1009.8 / 1039.7 / — | 7.3 / 84.7 / — |

**The converter in Blood and the one in Rust**, by number of threads (time, ms / peak, MB / million instructions)

| Module | Converter | 1 | 2 | 4 |
|---|---|---|---|---|
| sqlite | Blood | 21.0 / 5.2 / 204.6 | 11.8 / 6.3 / 205.2 | 8.5 / 7.7 / 205.5 |
| sqlite | Rust | 24.9 / 26.7 / 224.2 | 15.8 / 30.7 / 224.4 | 13.4 / 41.3 / 224.7 |
| esbuild | Blood | 313.6 / 34.6 / 3996.6 | 164.9 / 40.0 / 3998.2 | 101.7 / 45.2 / 3999.5 |
| esbuild | Rust | 335.9 / 80.8 / 4489.6 | 200.3 / 107.4 / 4489.8 | 135.5 / 138.1 / 4491.3 |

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
