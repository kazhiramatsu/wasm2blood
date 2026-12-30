# KPIs (63d1f59)

| Kind | KPI | Limit | Before | Now | Verdict |
|---|---|---|---|---|---|
| record | Workloads | at least 8 | 8 | 8 | — |
| record | Processor of the host | at least 0 | — | 3460 | — |
| **must** | Wrong results | at most 0 | 0 | 0 | ✅ |
| **must** | Run time vs wasm2go (worst) | below 1 | — | 0.89 | ✅ |
| **must** | Peak memory at run time vs wasm2go (worst) | below 1 | 0.93 | 0.93 | ✅ |
| **must** | Translation time vs wasm2go (worst) | below 1 | 0.01 | 0.01 | ✅ |
| **must** | Peak memory of translation vs wasm2go (worst) | below 1 | 0.09 | 0.09 | ✅ |
| record | Translate + build time vs wasm2go | below 1 | 1.86 | 1.82 | — |
| record | Peak memory of translate + build vs wasm2go | below 1 | 2.30 | 2.29 | — |
| **must** | Memory growth over repetitions | at most 0 | 0 | 0 | ✅ |
| goal | Run time vs wasm2go (mean) | at most 0.80 | — | 0.79 | ✅ |
| goal | Peak memory at run time vs wasm2go (mean) | at most 0.70 | 0.60 | 0.61 | ✅ |
| goal | Instructions vs wasm2go (worst) | at most 1 | 0.96 | 0.96 | ✅ |
| goal | Instructions vs wasm2go (mean) | at most 0.80 | 0.69 | 0.69 | ✅ |
| **must** | Run time vs wasm2go default (worst) | below 1 | — | 0.81 | ✅ |
| **must** | Peak memory at run time vs wasm2go default (worst) | below 1 | 0.92 | 0.92 | ✅ |
| **must** | Translation time vs wasm2go default (worst) | below 1 | 0.00 | 0.00 | ✅ |
| **must** | Peak memory of translation vs wasm2go default (worst) | below 1 | 0.02 | 0.02 | ✅ |
| record | Translate + build time vs wasm2go default | below 1 | 0.73 | 0.72 | — |
| record | Peak memory of translate + build vs wasm2go default | below 1 | 2.25 | 2.29 | — |
| goal | Run time vs wasm2go default (mean) | at most 0.80 | — | 0.73 | ✅ |
| goal | Instructions vs wasm2go default (mean) | at most 0.80 | 0.67 | 0.67 | ✅ |
| goal | Run time vs WAVM (mean) | at most 1 | — | 0.98 | ✅ |
| goal | Run time vs WAVM (worst) | at most 1 | — | 1.11 | ⚠️ not reached yet |
| goal | Instructions vs WAVM (mean) | at most 1 | 0.95 | 0.95 | ✅ |
| record | Run time vs native (mean) | at most 1 | — | 1.03 | — |
| goal | Default arena vs original malloc | at most 0.90 | — | 0.90 | ✅ |
| goal | --fast vs default | at most 0.95 | — | 0.95 | ⚠️ not reached yet |
| goal | Heap size vs original malloc (worst) | at most 1.50 | 1.45 | 1.45 | ✅ |
| goal | Physical memory per instance (KB) | at most 64 | — | 3.35 | ✅ |
| goal | Functions translated (%) | at least 100 | 100 | 100 | ✅ |
| goal | Source growth (worst, factor) | at most 8 | 5.81 | 5.81 | ✅ |
| goal | Allocations in the translator (per function) | at most 0.50 | 0.27 | 0.27 | ✅ |
| **must** | Official spec tests failed | at most 0 | 0 | 0 | ✅ |
| record | Official spec tests covered (%) | at least 100 | 85.60 | 85.60 | — |
| **must** | Differences from wasmtime in fuzzing | at most 0 | 0 | 0 | ✅ |
| **must** | Out-of-bounds accesses that trap with `--strict` (%) | at least 100 | 100 | 100 | ✅ |
| record | Run time with `--strict` vs default | at most 1 | — | 1.53 | — |

## Details

**Compared with wasm2go -pure** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 71.6 / 112.1 / **0.64** | 3.9 / 7.3 / **0.53** | 1052.8 / 1505.1 / **0.70** |
| run md5 | 52.2 / 64.7 / **0.81** | 3.9 / 7.5 / **0.52** | 336.2 / 349.7 / **0.96** |
| run crc32 | 14.7 / 18.1 / **0.81** | 3.9 / 7.6 / **0.51** | 142.6 / 285.5 / **0.50** |
| run blake3 | 38.2 / 47.1 / **0.81** | 3.9 / 7.6 / **0.51** | 529.5 / 638.9 / **0.83** |
| run zstd | 28.7 / 35.3 / **0.81** | 53.5 / 57.7 / **0.93** | 405.7 / 733.2 / **0.55** |
| run json | 73.4 / 89.9 / **0.82** | 42.4 / 51.2 / **0.83** | 1018.3 / 1528.3 / **0.67** |
| run json_small | 75.0 / 98.3 / **0.76** | 3.9 / 7.3 / **0.53** | 1252.0 / 2020.2 / **0.62** |
| run sqlite | 78.7 / 88.0 / **0.89** | 7.3 / 11.8 / **0.62** | 1126.5 / 1445.0 / **0.78** |
| translate zstd | 2.8 / 312.0 / **0.01** | 3.4 / 36.6 / **0.09** | 15.1 / 4305.7 / **0.00** |
| translate cjson | 2.5 / 435.4 / **0.01** | 3.2 / 53.7 / **0.06** | 11.5 / 6075.1 / **0.00** |
| translate sqlite | 9.1 / 4866.8 / **0.00** | 8.2 / 421.2 / **0.02** | 205.6 / 69049.3 / **0.00** |
| translate + build zstd | 1686.6 / 926.2 / **1.82** | 345.1 / 150.5 / **2.29** | — |

**Compared with wasm2go default** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 71.6 / 113.0 / **0.63** | 3.9 / 8.2 / **0.48** | 1052.8 / 1507.7 / **0.70** |
| run md5 | 52.2 / 64.7 / **0.81** | 3.9 / 8.2 / **0.48** | 336.2 / 349.6 / **0.96** |
| run crc32 | 14.7 / 18.2 / **0.80** | 3.9 / 8.3 / **0.47** | 142.6 / 285.6 / **0.50** |
| run blake3 | 38.2 / 48.3 / **0.79** | 3.9 / 8.2 / **0.48** | 529.5 / 646.7 / **0.82** |
| run zstd | 28.7 / 35.9 / **0.80** | 53.5 / 58.2 / **0.92** | 405.7 / 740.5 / **0.55** |
| run json | 73.4 / 108.8 / **0.67** | 42.4 / 51.9 / **0.82** | 1018.3 / 1633.7 / **0.62** |
| run json_small | 75.0 / 115.4 / **0.65** | 3.9 / 8.2 / **0.48** | 1252.0 / 2137.8 / **0.59** |
| run sqlite | 78.7 / 105.0 / **0.75** | 7.3 / 11.5 / **0.63** | 1126.5 / 1538.9 / **0.73** |
| translate zstd | 2.8 / 2102.1 / **0.00** | 3.4 / 154.8 / **0.02** | 15.1 / 31416.7 / **0.00** |
| translate cjson | 2.5 / 6094.2 / **0.00** | 3.2 / 404.2 / **0.01** | 11.5 / 99959.6 / **0.00** |
| translate sqlite | 9.1 / 33634.3 / **0.00** | 8.2 / 1500.4 / **0.01** | 205.6 / 570435.4 / **0.00** |
| translate + build zstd | 1686.6 / 2353.2 / **0.72** | 345.1 / 151.0 / **2.29** | — |

| Run | Time, ms (blood / WAVM / native) | Million instructions (blood / WAVM / native) | Peak, MB (blood / WAVM / native) |
|---|---|---|---|
| sha256 | 71.6 / 70.8 / 72.8 | 1052.8 / 1038.9 / 1007.7 | 3.9 / 45.7 / 3.1 |
| md5 | 52.2 / 52.2 / 51.7 | 336.2 / 336.4 / 319.9 | 3.9 / 45.7 / 3.1 |
| crc32 | 14.7 / 14.7 / 16.6 | 142.6 / 156.5 / 151.0 | 3.9 / 45.7 / 3.1 |
| blake3 | 38.2 / 37.2 / 37.6 | 529.5 / 550.1 / 522.0 | 3.9 / 45.8 / 3.1 |
| zstd | 28.7 / 29.8 / 21.4 | 405.7 / 417.2 / 262.5 | 53.5 / 93.8 / 44.5 |
| json | 73.4 / 79.0 / 83.7 | 1018.3 / 1123.8 / 1030.8 | 42.4 / 90.5 / 51.6 |
| json_small | 75.0 / 93.3 / 62.9 | 1252.0 / 1584.0 / 1216.7 | 3.9 / 46.4 / 3.1 |
| sqlite | 78.7 / 71.0 / — | 1126.5 / 1039.3 / — | 7.3 / 81.3 / — |

**The converter in Blood and the one in Rust**, by number of threads (time, ms / peak, MB / million instructions)

| Module | Converter | 1 | 2 | 4 |
|---|---|---|---|---|
| sqlite | Blood | 21.1 / 5.3 / 204.7 | 11.7 / 6.4 / 205.3 | 8.4 / 7.9 / 205.5 |
| sqlite | Rust | 24.8 / 24.5 / 222.8 | 15.8 / 30.3 / 223.0 | 13.7 / 39.2 / 223.2 |
| esbuild | Blood | 317.5 / 34.4 / 4026.4 | 166.8 / 40.4 / 4028.1 | 101.6 / 47.3 / 4029.2 |
| esbuild | Rust | 336.0 / 87.2 / 4497.9 | 198.8 / 107.6 / 4498.3 | 134.2 / 135.9 / 4499.4 |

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
