# KPIs (8992460)

| Kind | KPI | Limit | Before | Now | Verdict |
|---|---|---|---|---|---|
| record | Workloads | at least 8 | 8 | 8 | — |
| record | Processor of the host | at least 0 | 3460 | 3401 | — |
| **must** | Wrong results | at most 0 | 0 | 0 | ✅ |
| **must** | Run time vs wasm2go (worst) | below 1 | 0.83 | 0.83 | ✅ |
| **must** | Peak memory at run time vs wasm2go (worst) | below 1 | 0.93 | 0.93 | ✅ |
| **must** | Translation time vs wasm2go (worst) | below 1 | 0.01 | 0.01 | ✅ |
| **must** | Peak memory of translation vs wasm2go (worst) | below 1 | 0.09 | 0.09 | ✅ |
| record | Translate + build time vs wasm2go | below 1 | 1.82 | 1.89 | — |
| record | Peak memory of translate + build vs wasm2go | below 1 | 1.95 | 1.94 | — |
| **must** | Memory growth over repetitions | at most 0 | 0 | 0 | ✅ |
| goal | Run time vs wasm2go (mean) | at most 0.80 | 0.71 | 0.70 | ✅ |
| goal | Peak memory at run time vs wasm2go (mean) | at most 0.70 | 0.61 | 0.59 | ✅ |
| goal | Instructions vs wasm2go (worst) | at most 1 | 0.96 | 0.96 | ✅ |
| goal | Instructions vs wasm2go (mean) | at most 0.80 | 0.69 | 0.67 | ✅ |
| **must** | Run time vs wasm2go default (worst) | below 1 | 0.81 | 0.81 | ✅ |
| **must** | Peak memory at run time vs wasm2go default (worst) | below 1 | 0.92 | 0.92 | ✅ |
| **must** | Translation time vs wasm2go default (worst) | below 1 | 0.00 | 0.00 | ✅ |
| **must** | Peak memory of translation vs wasm2go default (worst) | below 1 | 0.02 | 0.02 | ✅ |
| record | Translate + build time vs wasm2go default | below 1 | 0.71 | 0.76 | — |
| record | Peak memory of translate + build vs wasm2go default | below 1 | 1.90 | 1.88 | — |
| goal | Run time vs wasm2go default (mean) | at most 0.80 | 0.68 | 0.66 | ✅ |
| goal | Instructions vs wasm2go default (mean) | at most 0.80 | 0.67 | 0.66 | ✅ |
| goal | Run time vs WAVM (mean) | at most 1 | 0.93 | 0.92 | ✅ |
| goal | Run time vs WAVM (worst) | at most 1 | 1.04 | 1.00 | ✅ |
| goal | Instructions vs WAVM (mean) | at most 1 | 0.95 | 0.93 | ✅ |
| record | Run time vs native (mean) | at most 1 | 1.02 | 1.01 | — |
| goal | Default arena vs original malloc | at most 0.90 | 0.91 | 0.91 | ⚠️ not reached yet |
| goal | --fast vs default | at most 0.95 | 0.97 | 0.97 | ⚠️ not reached yet |
| goal | Heap size vs original malloc (worst) | at most 1.50 | 1.45 | 1.45 | ✅ |
| goal | Physical memory per instance (KB) | at most 64 | 3.35 | 3.33 | ✅ |
| goal | Functions translated (%) | at least 100 | 100 | 100 | ✅ |
| goal | Source growth (worst, factor) | at most 8 | 5.76 | 5.74 | ✅ |
| goal | Allocations in the translator (per function) | at most 0.50 | 0.28 | 0.28 | ✅ |
| **must** | Official spec tests failed | at most 0 | 0 | 0 | ✅ |
| record | Official spec tests covered (%) | at least 100 | 85.60 | 85.59 | — |
| **must** | Differences from wasmtime in fuzzing | at most 0 | 0 | 0 | ✅ |
| **must** | Out-of-bounds accesses that trap with `--strict` (%) | at least 100 | 100 | 100 | ✅ |
| record | Run time with `--strict` vs default | at most 1 | 1.70 | 1.64 | — |

## Details

**Compared with wasm2go -pure** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 82.8 / 144.5 / **0.57** | 3.8 / 7.4 / **0.52** | 1051.8 / 1505.1 / **0.70** |
| run md5 | 48.5 / 60.8 / **0.80** | 3.8 / 7.7 / **0.50** | 336.2 / 349.6 / **0.96** |
| run crc32 | 13.9 / 21.3 / **0.65** | 3.8 / 7.3 / **0.51** | 142.6 / 285.5 / **0.50** |
| run blake3 | 46.7 / 56.6 / **0.83** | 3.8 / 7.8 / **0.48** | 535.9 / 638.9 / **0.84** |
| run zstd | 36.0 / 55.8 / **0.65** | 53.4 / 57.7 / **0.93** | 395.7 / 733.2 / **0.54** |
| run json | 87.7 / 120.9 / **0.73** | 42.2 / 51.4 / **0.82** | 993.2 / 1528.4 / **0.65** |
| run json_small | 94.9 / 146.5 / **0.65** | 3.8 / 7.4 / **0.51** | 1236.4 / 2020.3 / **0.61** |
| run sqlite | 97.0 / 127.6 / **0.76** | 7.2 / 11.7 / **0.61** | 1022.6 / 1445.1 / **0.71** |
| translate zstd | 3.9 / 421.5 / **0.01** | 3.4 / 37.2 / **0.09** | 15.1 / 4253.3 / **0.00** |
| translate cjson | 3.4 / 578.5 / **0.01** | 3.1 / 51.9 / **0.06** | 11.6 / 6050.6 / **0.00** |
| translate sqlite | 12.6 / 6415.9 / **0.00** | 8.4 / 485.2 / **0.02** | 206.4 / 68686.1 / **0.00** |
| translate + build zstd | 2556.6 / 1355.3 / **1.89** | 282.2 / 145.7 / **1.94** | — |

**Compared with wasm2go default** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 82.8 / 145.0 / **0.57** | 3.8 / 8.2 / **0.47** | 1051.8 / 1507.7 / **0.70** |
| run md5 | 48.5 / 60.8 / **0.80** | 3.8 / 8.3 / **0.46** | 336.2 / 349.6 / **0.96** |
| run crc32 | 13.9 / 21.2 / **0.65** | 3.8 / 8.3 / **0.46** | 142.6 / 285.6 / **0.50** |
| run blake3 | 46.7 / 57.7 / **0.81** | 3.8 / 8.2 / **0.46** | 535.9 / 646.7 / **0.83** |
| run zstd | 36.0 / 57.0 / **0.63** | 53.4 / 58.2 / **0.92** | 395.7 / 740.5 / **0.53** |
| run json | 87.7 / 138.3 / **0.63** | 42.2 / 51.9 / **0.81** | 993.2 / 1633.7 / **0.61** |
| run json_small | 94.9 / 162.5 / **0.58** | 3.8 / 8.2 / **0.46** | 1236.4 / 2137.8 / **0.58** |
| run sqlite | 97.0 / 144.8 / **0.67** | 7.2 / 11.6 / **0.62** | 1022.6 / 1538.9 / **0.66** |
| translate zstd | 3.9 / 2990.3 / **0.00** | 3.4 / 152.7 / **0.02** | 15.1 / 31100.4 / **0.00** |
| translate cjson | 3.4 / 8472.1 / **0.00** | 3.1 / 402.7 / **0.01** | 11.6 / 98062.1 / **0.00** |
| translate sqlite | 12.6 / 46451.3 / **0.00** | 8.4 / 1483.7 / **0.01** | 206.4 / 571898.9 / **0.00** |
| translate + build zstd | 2556.6 / 3358.9 / **0.76** | 282.2 / 150.5 / **1.88** | — |

| Run | Time, ms (blood / WAVM / native) | Million instructions (blood / WAVM / native) | Peak, MB (blood / WAVM / native) |
|---|---|---|---|
| sha256 | 82.8 / 96.9 / 84.1 | 1051.8 / 1044.1 / 1007.7 | 3.8 / 45.5 / 3.1 |
| md5 | 48.5 / 48.7 / 48.4 | 336.2 / 335.9 / 319.9 | 3.8 / 45.5 / 3.1 |
| crc32 | 13.9 / 14.3 / 14.9 | 142.6 / 156.5 / 151.0 | 3.8 / 45.5 / 3.1 |
| blake3 | 46.7 / 48.6 / 45.4 | 535.9 / 551.2 / 522.0 | 3.8 / 42.9 / 3.1 |
| zstd | 36.0 / 39.2 / 27.3 | 395.7 / 419.2 / 262.5 | 53.4 / 93.7 / 44.4 |
| json | 87.7 / 97.8 / 108.9 | 993.2 / 1123.2 / 1030.8 | 42.2 / 90.3 / 51.6 |
| json_small | 94.9 / 121.1 / 88.9 | 1236.4 / 1583.5 / 1216.7 | 3.8 / 46.5 / 3.1 |
| sqlite | 97.0 / 98.1 / — | 1022.6 / 1037.7 / — | 7.2 / 80.8 / — |

**The converter in Blood and the one in Rust**, by number of threads (time, ms / peak, MB / million instructions)

| Module | Converter | 1 | 2 | 4 |
|---|---|---|---|---|
| sqlite | Blood | 27.3 / 5.2 / 205.4 | 15.7 / 6.4 / 206.1 | 11.9 / 7.8 / 206.3 |
| sqlite | Rust | 30.1 / 26.7 / 223.8 | 19.2 / 30.4 / 224.0 | 17.1 / 41.0 / 224.2 |
| esbuild | Blood | 412.5 / 34.4 / 4025.1 | 220.0 / 40.1 / 4026.8 | 134.9 / 44.3 / 4027.9 |
| esbuild | Rust | 431.5 / 89.3 / 4494.5 | 254.9 / 107.4 / 4495.0 | 172.0 / 135.9 / 4496.1 |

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
