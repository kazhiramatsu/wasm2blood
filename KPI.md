# KPIs (926cff8)

| Kind | KPI | Limit | Before | Now | Verdict |
|---|---|---|---|---|---|
| record | Workloads | at least 8 | 8 | 8 | — |
| record | Processor of the host | at least 0 | 3460 | 3401 | — |
| **must** | Wrong results | at most 0 | 0 | 0 | ✅ |
| **must** | Run time vs wasm2go (worst) | below 1 | 0.83 | 0.82 | ✅ |
| **must** | Peak memory at run time vs wasm2go (worst) | below 1 | 0.93 | 0.93 | ✅ |
| **must** | Translation time vs wasm2go (worst) | below 1 | 0.01 | 0.01 | ✅ |
| **must** | Peak memory of translation vs wasm2go (worst) | below 1 | 0.09 | 0.09 | ✅ |
| record | Translate + build time vs wasm2go | below 1 | 2.00 | 2.02 | — |
| record | Peak memory of translate + build vs wasm2go | below 1 | 1.86 | 2.43 | — |
| **must** | Memory growth over repetitions | at most 0 | 0 | 0 | ✅ |
| goal | Run time vs wasm2go (mean) | at most 0.80 | 0.70 | 0.69 | ✅ |
| goal | Peak memory at run time vs wasm2go (mean) | at most 0.70 | 0.61 | 0.61 | ✅ |
| goal | Instructions vs wasm2go (worst) | at most 1 | 0.96 | 0.96 | ✅ |
| goal | Instructions vs wasm2go (mean) | at most 0.80 | 0.67 | 0.67 | ✅ |
| **must** | Run time vs wasm2go default (worst) | below 1 | 0.81 | 0.81 | ✅ |
| **must** | Peak memory at run time vs wasm2go default (worst) | below 1 | 0.92 | 0.92 | ✅ |
| **must** | Translation time vs wasm2go default (worst) | below 1 | 0.00 | 0.00 | ✅ |
| **must** | Peak memory of translation vs wasm2go default (worst) | below 1 | 0.02 | 0.02 | ✅ |
| record | Translate + build time vs wasm2go default | below 1 | 0.79 | 0.80 | — |
| record | Peak memory of translate + build vs wasm2go default | below 1 | 1.80 | 2.41 | — |
| goal | Run time vs wasm2go default (mean) | at most 0.80 | 0.66 | 0.66 | ✅ |
| goal | Instructions vs wasm2go default (mean) | at most 0.80 | 0.65 | 0.65 | ✅ |
| goal | Run time vs WAVM (mean) | at most 1 | 0.92 | 0.92 | ✅ |
| goal | Run time vs WAVM (worst) | at most 1 | 1.00 | 1.00 | ✅ |
| goal | Instructions vs WAVM (mean) | at most 1 | 0.93 | 0.93 | ✅ |
| record | Run time vs native (mean) | at most 1 | 1.01 | 1.01 | — |
| goal | Default arena vs original malloc | at most 0.90 | 0.91 | 0.90 | ⚠️ not reached yet |
| goal | --fast vs default | at most 0.95 | 0.97 | 0.99 | ⚠️ not reached yet |
| goal | Heap size vs original malloc (worst) | at most 1.50 | 1.45 | 1.45 | ✅ |
| goal | Physical memory per instance (KB) | at most 64 | 3.33 | 3.32 | ✅ |
| goal | Functions translated (%) | at least 100 | 100 | 100 | ✅ |
| goal | Source growth (worst, factor) | at most 8 | 5.47 | 5.47 | ✅ |
| goal | Allocations in the translator (per function) | at most 0.50 | 0.28 | 0.28 | ✅ |
| **must** | Official spec tests failed | at most 0 | 0 | 0 | ✅ |
| record | Official spec tests covered (%) | at least 100 | 85.59 | 85.59 | — |
| **must** | Differences from wasmtime in fuzzing | at most 0 | 0 | 0 | ✅ |
| **must** | Out-of-bounds accesses that trap with `--strict` (%) | at least 100 | 100 | 100 | ✅ |
| record | Run time with `--strict` vs default | at most 1 | 1.64 | 1.73 | — |

## Details

**Compared with wasm2go -pure** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 82.8 / 144.5 / **0.57** | 4.0 / 7.3 / **0.54** | 1051.8 / 1505.1 / **0.70** |
| run md5 | 48.5 / 60.8 / **0.80** | 3.9 / 7.6 / **0.51** | 336.2 / 349.6 / **0.96** |
| run crc32 | 13.9 / 21.3 / **0.65** | 4.0 / 7.5 / **0.53** | 142.6 / 285.5 / **0.50** |
| run blake3 | 46.6 / 56.6 / **0.82** | 4.0 / 7.7 / **0.52** | 536.6 / 639.0 / **0.84** |
| run zstd | 34.7 / 54.7 / **0.63** | 53.4 / 57.7 / **0.93** | 387.1 / 733.2 / **0.53** |
| run json | 87.3 / 120.8 / **0.72** | 42.4 / 51.1 / **0.83** | 987.4 / 1528.4 / **0.65** |
| run json_small | 94.4 / 146.5 / **0.64** | 4.0 / 7.2 / **0.55** | 1234.9 / 2020.2 / **0.61** |
| run sqlite | 95.4 / 127.0 / **0.75** | 7.4 / 11.7 / **0.63** | 1010.3 / 1445.0 / **0.70** |
| translate zstd | 3.6 / 413.7 / **0.01** | 3.4 / 36.5 / **0.09** | 12.8 / 4299.9 / **0.00** |
| translate cjson | 3.3 / 558.5 / **0.01** | 3.1 / 52.0 / **0.06** | 9.8 / 6077.2 / **0.00** |
| translate sqlite | 10.1 / 6250.1 / **0.00** | 7.6 / 416.1 / **0.02** | 176.9 / 68785.9 / **0.00** |
| translate + build zstd | 2596.5 / 1285.7 / **2.02** | 370.1 / 152.6 / **2.43** | — |

**Compared with wasm2go default** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 82.8 / 145.0 / **0.57** | 4.0 / 8.2 / **0.48** | 1051.8 / 1507.7 / **0.70** |
| run md5 | 48.5 / 60.8 / **0.80** | 3.9 / 8.2 / **0.48** | 336.2 / 349.6 / **0.96** |
| run crc32 | 13.9 / 21.2 / **0.65** | 4.0 / 8.2 / **0.48** | 142.6 / 285.6 / **0.50** |
| run blake3 | 46.6 / 57.6 / **0.81** | 4.0 / 8.2 / **0.49** | 536.6 / 646.8 / **0.83** |
| run zstd | 34.7 / 55.8 / **0.62** | 53.4 / 58.4 / **0.92** | 387.1 / 740.5 / **0.52** |
| run json | 87.3 / 138.2 / **0.63** | 42.4 / 52.0 / **0.81** | 987.4 / 1633.7 / **0.60** |
| run json_small | 94.4 / 162.9 / **0.58** | 4.0 / 8.2 / **0.49** | 1234.9 / 2137.8 / **0.58** |
| run sqlite | 95.4 / 143.7 / **0.66** | 7.4 / 11.6 / **0.64** | 1010.3 / 1538.9 / **0.66** |
| translate zstd | 3.6 / 2902.9 / **0.00** | 3.4 / 156.0 / **0.02** | 12.8 / 31150.1 / **0.00** |
| translate cjson | 3.3 / 8271.4 / **0.00** | 3.1 / 404.3 / **0.01** | 9.8 / 98691.6 / **0.00** |
| translate sqlite | 10.1 / 44941.3 / **0.00** | 7.6 / 1546.3 / **0.00** | 176.9 / 569877.6 / **0.00** |
| translate + build zstd | 2596.5 / 3236.7 / **0.80** | 370.1 / 153.3 / **2.41** | — |

| Run | Time, ms (blood / WAVM / native) | Million instructions (blood / WAVM / native) | Peak, MB (blood / WAVM / native) |
|---|---|---|---|
| sha256 | 82.8 / 96.9 / 84.1 | 1051.8 / 1044.1 / 1007.7 | 4.0 / 45.5 / 2.9 |
| md5 | 48.5 / 48.7 / 48.4 | 336.2 / 335.9 / 319.9 | 3.9 / 45.5 / 2.9 |
| crc32 | 13.9 / 14.3 / 14.9 | 142.6 / 156.5 / 151.0 | 4.0 / 45.5 / 2.9 |
| blake3 | 46.6 / 48.6 / 45.4 | 536.6 / 551.2 / 522.0 | 4.0 / 45.5 / 2.9 |
| zstd | 34.7 / 37.9 / 26.3 | 387.1 / 419.2 / 262.5 | 53.4 / 93.6 / 44.5 |
| json | 87.3 / 97.8 / 108.8 | 987.4 / 1123.2 / 1030.8 | 42.4 / 90.3 / 51.6 |
| json_small | 94.4 / 121.2 / 88.9 | 1234.9 / 1583.6 / 1216.7 | 4.0 / 46.4 / 2.9 |
| sqlite | 95.4 / 97.5 / — | 1010.3 / 1036.4 / — | 7.4 / 80.8 / — |

**The converter in Blood and the one in Rust**, by number of threads (time, ms / peak, MB / million instructions)

| Module | Converter | 1 | 2 | 4 |
|---|---|---|---|---|
| sqlite | Blood | 24.2 / 5.2 / 176.0 | 14.5 / 6.4 / 176.6 | 10.3 / 8.0 / 176.9 |
| sqlite | Rust | 29.6 / 26.7 / 224.2 | 18.8 / 30.3 / 224.4 | 16.6 / 40.9 / 224.7 |
| esbuild | Blood | 357.5 / 34.4 / 3533.3 | 195.3 / 39.8 / 3535.2 | 119.8 / 44.1 / 3536.2 |
| esbuild | Rust | 422.1 / 89.3 / 4489.3 | 251.4 / 109.5 / 4489.9 | 168.1 / 142.2 / 4491.0 |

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
