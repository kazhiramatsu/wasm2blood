# KPIs (2daffe2)

| Kind | KPI | Limit | Before | Now | Verdict |
|---|---|---|---|---|---|
| record | Workloads | at least 8 | 8 | 8 | — |
| record | Processor of the host | at least 0 | 3460 | 3460 | — |
| **must** | Wrong results | at most 0 | 0 | 0 | ✅ |
| **must** | Run time vs wasm2go (worst) | below 1 | 0.89 | 0.88 | ✅ |
| **must** | Peak memory at run time vs wasm2go (worst) | below 1 | 0.93 | 0.93 | ✅ |
| **must** | Translation time vs wasm2go (worst) | below 1 | 0.01 | 0.01 | ✅ |
| **must** | Peak memory of translation vs wasm2go (worst) | below 1 | 0.09 | 0.09 | ✅ |
| record | Translate + build time vs wasm2go | below 1 | 1.79 | 1.82 | — |
| record | Peak memory of translate + build vs wasm2go | below 1 | 2.36 | 1.95 | — |
| **must** | Memory growth over repetitions | at most 0 | 0 | 0 | ✅ |
| goal | Run time vs wasm2go (mean) | at most 0.80 | 0.79 | 0.79 | ✅ |
| goal | Peak memory at run time vs wasm2go (mean) | at most 0.70 | 0.60 | 0.61 | ✅ |
| goal | Instructions vs wasm2go (worst) | at most 1 | 0.96 | 0.96 | ✅ |
| goal | Instructions vs wasm2go (mean) | at most 0.80 | 0.69 | 0.69 | ✅ |
| **must** | Run time vs wasm2go default (worst) | below 1 | 0.81 | 0.81 | ✅ |
| **must** | Peak memory at run time vs wasm2go default (worst) | below 1 | 0.92 | 0.92 | ✅ |
| **must** | Translation time vs wasm2go default (worst) | below 1 | 0.00 | 0.00 | ✅ |
| **must** | Peak memory of translation vs wasm2go default (worst) | below 1 | 0.02 | 0.02 | ✅ |
| record | Translate + build time vs wasm2go default | below 1 | 0.71 | 0.71 | — |
| record | Peak memory of translate + build vs wasm2go default | below 1 | 2.30 | 1.90 | — |
| goal | Run time vs wasm2go default (mean) | at most 0.80 | 0.73 | 0.73 | ✅ |
| goal | Instructions vs wasm2go default (mean) | at most 0.80 | 0.67 | 0.67 | ✅ |
| goal | Run time vs WAVM (mean) | at most 1 | 0.98 | 0.97 | ✅ |
| goal | Run time vs WAVM (worst) | at most 1 | 1.11 | 1.09 | ⚠️ not reached yet |
| goal | Instructions vs WAVM (mean) | at most 1 | 0.95 | 0.95 | ✅ |
| record | Run time vs native (mean) | at most 1 | 1.03 | 1.04 | — |
| goal | Default arena vs original malloc | at most 0.90 | 0.91 | 0.92 | ⚠️ not reached yet |
| goal | --fast vs default | at most 0.95 | 0.96 | 0.96 | ⚠️ not reached yet |
| goal | Heap size vs original malloc (worst) | at most 1.50 | 1.45 | 1.45 | ✅ |
| goal | Physical memory per instance (KB) | at most 64 | 3.34 | 3.32 | ✅ |
| goal | Functions translated (%) | at least 100 | 100 | 100 | ✅ |
| goal | Source growth (worst, factor) | at most 8 | 5.81 | 5.76 | ✅ |
| goal | Allocations in the translator (per function) | at most 0.50 | 0.28 | 0.28 | ✅ |
| **must** | Official spec tests failed | at most 0 | 0 | 0 | ✅ |
| record | Official spec tests covered (%) | at least 100 | 85.60 | 85.60 | — |
| **must** | Differences from wasmtime in fuzzing | at most 0 | 0 | 0 | ✅ |
| **must** | Out-of-bounds accesses that trap with `--strict` (%) | at least 100 | 100 | 100 | ✅ |
| record | Run time with `--strict` vs default | at most 1 | 1.54 | 1.54 | — |

## Details

**Compared with wasm2go -pure** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 71.4 / 112.1 / **0.64** | 3.9 / 7.2 / **0.55** | 1052.8 / 1505.1 / **0.70** |
| run md5 | 52.2 / 64.7 / **0.81** | 4.0 / 7.4 / **0.53** | 336.2 / 349.6 / **0.96** |
| run crc32 | 14.6 / 18.1 / **0.81** | 3.9 / 7.5 / **0.52** | 142.6 / 285.6 / **0.50** |
| run blake3 | 38.2 / 47.1 / **0.81** | 3.9 / 7.5 / **0.52** | 529.5 / 638.9 / **0.83** |
| run zstd | 28.4 / 35.0 / **0.81** | 53.5 / 57.5 / **0.93** | 405.7 / 733.2 / **0.55** |
| run json | 71.9 / 89.1 / **0.81** | 42.3 / 51.3 / **0.82** | 1014.7 / 1528.4 / **0.66** |
| run json_small | 75.1 / 98.3 / **0.76** | 3.9 / 7.3 / **0.54** | 1251.8 / 2020.2 / **0.62** |
| run sqlite | 77.0 / 87.7 / **0.88** | 7.2 / 11.8 / **0.61** | 1108.0 / 1445.0 / **0.77** |
| translate zstd | 2.7 / 304.8 / **0.01** | 3.4 / 36.1 / **0.09** | 15.1 / 4270.9 / **0.00** |
| translate cjson | 2.4 / 416.9 / **0.01** | 3.1 / 52.5 / **0.06** | 11.6 / 6032.1 / **0.00** |
| translate sqlite | 8.3 / 4651.6 / **0.00** | 7.7 / 495.6 / **0.02** | 206.2 / 68958.7 / **0.00** |
| translate + build zstd | 1636.3 / 899.1 / **1.82** | 288.4 / 147.7 / **1.95** | — |

**Compared with wasm2go default** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 71.4 / 113.0 / **0.63** | 3.9 / 8.2 / **0.48** | 1052.8 / 1507.8 / **0.70** |
| run md5 | 52.2 / 64.7 / **0.81** | 4.0 / 8.2 / **0.48** | 336.2 / 349.6 / **0.96** |
| run crc32 | 14.6 / 18.2 / **0.80** | 3.9 / 8.2 / **0.47** | 142.6 / 285.6 / **0.50** |
| run blake3 | 38.2 / 48.3 / **0.79** | 3.9 / 8.2 / **0.47** | 529.5 / 646.8 / **0.82** |
| run zstd | 28.4 / 35.6 / **0.80** | 53.5 / 58.3 / **0.92** | 405.7 / 740.5 / **0.55** |
| run json | 71.9 / 108.0 / **0.67** | 42.3 / 52.0 / **0.81** | 1014.7 / 1633.7 / **0.62** |
| run json_small | 75.1 / 115.4 / **0.65** | 3.9 / 8.0 / **0.49** | 1251.8 / 2137.8 / **0.59** |
| run sqlite | 77.0 / 104.7 / **0.74** | 7.2 / 11.6 / **0.62** | 1108.0 / 1538.9 / **0.72** |
| translate zstd | 2.7 / 2017.3 / **0.00** | 3.4 / 151.7 / **0.02** | 15.1 / 31432.9 / **0.00** |
| translate cjson | 2.4 / 5922.7 / **0.00** | 3.1 / 415.0 / **0.01** | 11.6 / 101234.3 / **0.00** |
| translate sqlite | 8.3 / 32775.9 / **0.00** | 7.7 / 1587.8 / **0.00** | 206.2 / 577756.8 / **0.00** |
| translate + build zstd | 1636.3 / 2300.2 / **0.71** | 288.4 / 151.5 / **1.90** | — |

| Run | Time, ms (blood / WAVM / native) | Million instructions (blood / WAVM / native) | Peak, MB (blood / WAVM / native) |
|---|---|---|---|
| sha256 | 71.4 / 70.8 / 72.7 | 1052.8 / 1038.8 / 1007.7 | 3.9 / 45.7 / 3.1 |
| md5 | 52.2 / 52.2 / 51.7 | 336.2 / 336.4 / 319.9 | 4.0 / 45.6 / 3.1 |
| crc32 | 14.6 / 14.6 / 16.6 | 142.6 / 156.5 / 151.0 | 3.9 / 45.6 / 3.1 |
| blake3 | 38.2 / 37.1 / 37.6 | 529.5 / 550.1 / 522.0 | 3.9 / 45.8 / 3.1 |
| zstd | 28.4 / 29.5 / 21.2 | 405.7 / 417.2 / 262.5 | 53.5 / 93.8 / 44.5 |
| json | 71.9 / 77.5 / 79.6 | 1014.7 / 1123.8 / 1030.8 | 42.3 / 90.3 / 51.6 |
| json_small | 75.1 / 93.3 / 62.9 | 1251.8 / 1583.9 / 1216.7 | 3.9 / 46.4 / 3.1 |
| sqlite | 77.0 / 70.8 / — | 1108.0 / 1039.3 / — | 7.2 / 84.7 / — |

**The converter in Blood and the one in Rust**, by number of threads (time, ms / peak, MB / million instructions)

| Module | Converter | 1 | 2 | 4 |
|---|---|---|---|---|
| sqlite | Blood | 21.0 / 5.2 / 205.3 | 11.5 / 6.5 / 205.9 | 8.2 / 7.8 / 206.1 |
| sqlite | Rust | 24.6 / 26.7 / 223.7 | 15.5 / 30.3 / 223.9 | 13.4 / 41.3 / 224.1 |
| esbuild | Blood | 314.9 / 34.4 / 4024.7 | 164.8 / 40.2 / 4026.3 | 99.3 / 45.6 / 4027.7 |
| esbuild | Rust | 333.6 / 87.4 / 4494.3 | 198.0 / 109.7 / 4494.7 | 133.1 / 144.8 / 4495.9 |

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
