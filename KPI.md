# KPIs (884b5cf)

| Kind | KPI | Limit | Before | Now | Verdict |
|---|---|---|---|---|---|
| record | Workloads | at least 8 | 8 | 8 | — |
| **must** | Wrong results | at most 0 | 0 | 0 | ✅ |
| **must** | Run time vs wasm2go (worst) | below 1 | 0.83 | 0.83 | ✅ |
| **must** | Peak memory at run time vs wasm2go (worst) | below 1 | 0.93 | 0.93 | ✅ |
| **must** | Translation time vs wasm2go (worst) | below 1 | 0.01 | 0.01 | ✅ |
| **must** | Peak memory of translation vs wasm2go (worst) | below 1 | 0.10 | 0.09 | ✅ |
| record | Translate + build time vs wasm2go | below 1 | 1.83 | 1.88 | — |
| record | Peak memory of translate + build vs wasm2go | below 1 | 2.41 | 1.98 | — |
| **must** | Memory growth over repetitions | at most 0 | 0 | 0 | ✅ |
| goal | Run time vs wasm2go (mean) | at most 0.80 | 0.71 | 0.71 | ✅ |
| goal | Peak memory at run time vs wasm2go (mean) | at most 0.70 | 0.61 | 0.61 | ✅ |
| goal | Instructions vs wasm2go (worst) | at most 1 | 0.96 | 0.96 | ✅ |
| goal | Instructions vs wasm2go (mean) | at most 0.80 | 0.69 | 0.69 | ✅ |
| **must** | Run time vs wasm2go default (worst) | below 1 | 0.81 | 0.81 | ✅ |
| **must** | Peak memory at run time vs wasm2go default (worst) | below 1 | 0.92 | 0.92 | ✅ |
| **must** | Translation time vs wasm2go default (worst) | below 1 | 0.00 | 0.00 | ✅ |
| **must** | Peak memory of translation vs wasm2go default (worst) | below 1 | 0.02 | 0.02 | ✅ |
| record | Translate + build time vs wasm2go default | below 1 | 0.73 | 0.75 | — |
| record | Peak memory of translate + build vs wasm2go default | below 1 | 2.16 | 1.84 | — |
| goal | Run time vs wasm2go default (mean) | at most 0.80 | 0.68 | 0.68 | ✅ |
| goal | Instructions vs wasm2go default (mean) | at most 0.80 | 0.67 | 0.67 | ✅ |
| goal | Run time vs WAVM (mean) | at most 1 | 0.94 | 0.94 | ✅ |
| goal | Run time vs WAVM (worst) | at most 1 | 1.08 | 1.08 | ⚠️ not reached yet |
| goal | Instructions vs WAVM (mean) | at most 1 | 0.95 | 0.95 | ✅ |
| record | Run time vs native (mean) | at most 1 | 1.04 | 1.03 | — |
| goal | Default arena vs original malloc | at most 0.90 | 0.88 | 0.88 | ✅ |
| goal | --fast vs default | at most 0.95 | 0.96 | 0.97 | ⚠️ not reached yet |
| goal | Heap size vs original malloc (worst) | at most 1.50 | 1.45 | 1.45 | ✅ |
| goal | Physical memory per instance (KB) | at most 64 | 3.32 | 3.35 | ✅ |
| goal | Functions translated (%) | at least 100 | 100 | 100 | ✅ |
| goal | Source growth (worst, factor) | at most 8 | 5.81 | 5.81 | ✅ |
| goal | Allocations in the translator (per function) | at most 0.50 | 0.27 | 0.27 | ✅ |
| **must** | Official spec tests failed | at most 0 | 0 | 0 | ✅ |
| record | Official spec tests covered (%) | at least 100 | 85.60 | 85.60 | — |
| **must** | Differences from wasmtime in fuzzing | at most 0 | 0 | 0 | ✅ |
| **must** | Out-of-bounds accesses that trap with `--strict` (%) | at least 100 | 100 | 100 | ✅ |
| record | Run time with `--strict` vs default | at most 1 | 1.70 | 1.68 | — |

## Details

**Compared with wasm2go -pure** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 82.7 / 144.5 / **0.57** | 3.9 / 7.3 / **0.53** | 1052.8 / 1505.1 / **0.70** |
| run md5 | 48.5 / 60.8 / **0.80** | 3.9 / 7.5 / **0.52** | 336.2 / 349.6 / **0.96** |
| run crc32 | 13.9 / 21.3 / **0.65** | 3.9 / 7.3 / **0.53** | 142.6 / 285.6 / **0.50** |
| run blake3 | 46.9 / 56.6 / **0.83** | 3.9 / 7.5 / **0.52** | 529.5 / 638.9 / **0.83** |
| run zstd | 36.6 / 54.8 / **0.67** | 53.5 / 57.4 / **0.93** | 405.7 / 733.2 / **0.55** |
| run json | 90.6 / 120.8 / **0.75** | 42.4 / 51.3 / **0.83** | 1018.3 / 1528.3 / **0.67** |
| run json_small | 96.6 / 146.8 / **0.66** | 4.0 / 7.2 / **0.55** | 1252.0 / 2020.3 / **0.62** |
| run sqlite | 105.4 / 126.9 / **0.83** | 7.3 / 11.7 / **0.62** | 1155.9 / 1445.0 / **0.80** |
| translate zstd | 3.8 / 405.3 / **0.01** | 3.4 / 35.9 / **0.09** | 15.1 / 4261.9 / **0.00** |
| translate cjson | 3.3 / 566.4 / **0.01** | 3.1 / 52.7 / **0.06** | 11.5 / 6052.6 / **0.00** |
| translate sqlite | 10.5 / 6236.9 / **0.00** | 7.8 / 403.0 / **0.02** | 205.1 / 68629.6 / **0.00** |
| translate + build zstd | 2409.3 / 1280.7 / **1.88** | 281.1 / 142.1 / **1.98** | — |

**Compared with wasm2go default** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 82.7 / 145.0 / **0.57** | 3.9 / 8.0 / **0.49** | 1052.8 / 1507.7 / **0.70** |
| run md5 | 48.5 / 60.8 / **0.80** | 3.9 / 8.3 / **0.47** | 336.2 / 349.6 / **0.96** |
| run crc32 | 13.9 / 21.2 / **0.65** | 3.9 / 8.3 / **0.47** | 142.6 / 285.6 / **0.50** |
| run blake3 | 46.9 / 57.6 / **0.81** | 3.9 / 8.2 / **0.48** | 529.5 / 646.7 / **0.82** |
| run zstd | 36.6 / 55.3 / **0.66** | 53.5 / 58.4 / **0.92** | 405.7 / 740.5 / **0.55** |
| run json | 90.6 / 138.2 / **0.66** | 42.4 / 51.9 / **0.82** | 1018.3 / 1633.7 / **0.62** |
| run json_small | 96.6 / 162.7 / **0.59** | 4.0 / 8.2 / **0.49** | 1252.0 / 2137.8 / **0.59** |
| run sqlite | 105.4 / 143.9 / **0.73** | 7.3 / 11.6 / **0.63** | 1155.9 / 1538.9 / **0.75** |
| translate zstd | 3.8 / 2864.2 / **0.00** | 3.4 / 150.6 / **0.02** | 15.1 / 31111.7 / **0.00** |
| translate cjson | 3.3 / 8093.5 / **0.00** | 3.1 / 393.7 / **0.01** | 11.5 / 98489.2 / **0.00** |
| translate sqlite | 10.5 / 44579.6 / **0.00** | 7.8 / 1485.8 / **0.01** | 205.1 / 569255.1 / **0.00** |
| translate + build zstd | 2409.3 / 3226.8 / **0.75** | 281.1 / 152.7 / **1.84** | — |

| Run | Time, ms (blood / WAVM / native) | Million instructions (blood / WAVM / native) | Peak, MB (blood / WAVM / native) |
|---|---|---|---|
| sha256 | 82.7 / 97.0 / 84.1 | 1052.8 / 1044.1 / 1007.7 | 3.9 / 45.5 / 3.1 |
| md5 | 48.5 / 48.7 / 48.4 | 336.2 / 335.9 / 319.9 | 3.9 / 45.5 / 3.1 |
| crc32 | 13.9 / 14.3 / 14.9 | 142.6 / 156.5 / 151.0 | 3.9 / 45.5 / 3.1 |
| blake3 | 46.9 / 48.6 / 45.4 | 529.5 / 551.2 / 522.0 | 3.9 / 45.5 / 3.1 |
| zstd | 36.6 / 37.9 / 26.2 | 405.7 / 419.2 / 262.5 | 53.5 / 93.7 / 44.5 |
| json | 90.6 / 97.7 / 107.8 | 1018.3 / 1123.2 / 1030.8 | 42.4 / 90.3 / 51.6 |
| json_small | 96.6 / 121.0 / 88.8 | 1252.0 / 1583.6 / 1216.7 | 4.0 / 46.5 / 3.2 |
| sqlite | 105.4 / 97.4 / — | 1155.9 / 1036.7 / — | 7.3 / 80.9 / — |

**The converter in Blood and the one in Rust**, by number of threads (time, ms / peak, MB / million instructions)

| Module | Converter | 1 | 2 | 4 |
|---|---|---|---|---|
| sqlite | Blood | 26.5 / 5.2 / 204.2 | 15.1 / 6.4 / 204.8 | 10.7 / 7.8 / 205.0 |
| sqlite | Rust | 29.2 / 24.5 / 222.6 | 18.4 / 30.7 / 222.8 | 16.4 / 38.8 / 223.1 |
| esbuild | Blood | 402.9 / 34.5 / 4014.0 | 215.2 / 40.1 / 4015.7 | 130.6 / 44.5 / 4016.6 |
| esbuild | Rust | 423.9 / 86.3 / 4489.8 | 250.0 / 105.8 / 4490.2 | 167.5 / 137.9 / 4491.4 |

## How it is measured

| ID | KPI | How it is measured |
|---|---|---|
| `workloads` | Workloads | Number of workloads that the run-time KPIs cover. When it changes, those are not compared with the previous commit |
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
