# KPIs (2824565)

| Kind | KPI | Limit | Before | Now | Verdict |
|---|---|---|---|---|---|
| record | Workloads | at least 8 | 8 | 8 | — |
| record | Processor of the host | at least 0 | 3460 | 3401 | — |
| **must** | Wrong results | at most 0 | 0 | 0 | ✅ |
| **must** | Run time vs wasm2go (worst) | below 1 | 0.82 | 0.82 | ✅ |
| **must** | Peak memory at run time vs wasm2go (worst) | below 1 | 0.89 | 0.90 | ✅ |
| **must** | Translation time vs wasm2go (worst) | below 1 | 0.01 | 0.01 | ✅ |
| **must** | Peak memory of translation vs wasm2go (worst) | below 1 | 0.11 | 0.11 | ✅ |
| record | Translate + build time vs wasm2go | below 1 | 1.99 | 2.08 | — |
| record | Peak memory of translate + build vs wasm2go | below 1 | 2.30 | 2.02 | — |
| **must** | Memory growth over repetitions | at most 0 | 0 | 0 | ✅ |
| goal | Run time vs wasm2go (mean) | at most 0.80 | 0.69 | 0.69 | ✅ |
| goal | Peak memory at run time vs wasm2go (mean) | at most 0.70 | 0.52 | 0.52 | ✅ |
| goal | Instructions vs wasm2go (worst) | at most 1 | 0.96 | 0.96 | ✅ |
| goal | Instructions vs wasm2go (mean) | at most 0.80 | 0.66 | 0.66 | ✅ |
| **must** | Run time vs wasm2go default (worst) | below 1 | 0.81 | 0.81 | ✅ |
| **must** | Peak memory at run time vs wasm2go default (worst) | below 1 | 0.88 | 0.88 | ✅ |
| **must** | Translation time vs wasm2go default (worst) | below 1 | 0.00 | 0.00 | ✅ |
| **must** | Peak memory of translation vs wasm2go default (worst) | below 1 | 0.03 | 0.03 | ✅ |
| record | Translate + build time vs wasm2go default | below 1 | 0.77 | 0.83 | — |
| record | Peak memory of translate + build vs wasm2go default | below 1 | 2.13 | 1.88 | — |
| goal | Run time vs wasm2go default (mean) | at most 0.80 | 0.65 | 0.65 | ✅ |
| goal | Instructions vs wasm2go default (mean) | at most 0.80 | 0.65 | 0.65 | ✅ |
| goal | Run time vs WAVM (mean) | at most 1 | 0.91 | 0.91 | ✅ |
| goal | Run time vs WAVM (worst) | at most 1 | 1.00 | 1.00 | ✅ |
| goal | Instructions vs WAVM (mean) | at most 1 | 0.92 | 0.92 | ✅ |
| goal | Run time vs Wasmer (mean) | at most 0.90 | 0.84 | 0.84 | ✅ |
| goal | Run time vs Wasmer (worst) | at most 1 | 0.98 | 0.98 | ✅ |
| goal | Instructions vs Wasmer (mean) | at most 0.90 | 0.85 | 0.85 | ✅ |
| goal | Run time vs Wasmtime (mean) | at most 0.80 | 0.75 | 0.75 | ✅ |
| goal | Run time vs Wasmtime (worst) | at most 1 | 0.94 | 0.94 | ✅ |
| goal | Instructions vs Wasmtime (mean) | at most 0.80 | 0.73 | 0.73 | ✅ |
| record | Run time vs native (mean) | at most 1 | 1.01 | 1.02 | — |
| record | SIMD programs and loops | at least 57 | 57 | 57 | — |
| record | SIMD instructions that Blood does not hold up | at least 50 | 40 | 40 | — |
| **must** | SIMD: run time vs Wasmer (mean) | below 1 | 0.26 | 0.26 | ✅ |
| **must** | SIMD: run time vs Wasmer (worst) | at most 1.02 | 1.00 | 1.00 | ✅ |
| **must** | SIMD: run time vs Wasmtime (mean) | below 1 | 0.64 | 0.64 | ✅ |
| **must** | SIMD: run time vs Wasmtime (worst) | at most 1.02 | 0.98 | 0.98 | ✅ |
| **must** | SIMD: run time vs wasm2go (worst) | below 1 | 0.04 | 0.04 | ✅ |
| **must** | SIMD: run time vs wasm2go default (worst) | below 1 | 0.30 | 0.30 | ✅ |
| **must** | SIMD: peak memory vs wasm2go (worst) | below 1 | 0.49 | 0.50 | ✅ |
| **must** | SIMD: peak memory vs wasm2go default (worst) | below 1 | 0.48 | 0.48 | ✅ |
| **must** | SIMD instructions vs Wasmer (mean) | below 1 | 0.39 | 0.39 | ✅ |
| **must** | SIMD instructions vs Wasmtime (mean) | below 1 | 0.91 | 0.91 | ✅ |
| **must** | SIMD instructions slower than in Wasmer or Wasmtime | at most 0 | 0 | 0 | ✅ |
| goal | SIMD: run time vs WAVM (mean) | at most 1 | 0.78 | 0.78 | ✅ |
| goal | SIMD instructions vs WAVM (mean) | at most 1 | 0.73 | 0.73 | ✅ |
| goal | SIMD instructions vs wasm2go default (mean) | at most 1 | 0.47 | 0.47 | ✅ |
| record | SIMD: run time vs native (mean) | at most 1 | 0.98 | 0.99 | — |
| **must** | Exceptions: run time vs Wasmer (worst) | below 1 | 0.68 | 0.68 | ✅ |
| **must** | Exceptions: run time vs Wasmtime (worst) | below 1 | 0.58 | 0.59 | ✅ |
| record | Exceptions: run time vs native (mean) | at most 1 | 0.28 | 0.28 | — |
| **must** | Tail calls: run time vs Wasmer (worst) | below 1 | 0.90 | 0.89 | ✅ |
| **must** | Tail calls: run time vs Wasmtime (worst) | below 1 | 0.76 | 0.77 | ✅ |
| record | Tail calls: run time vs native (mean) | at most 1 | 1.09 | 1.10 | — |
| **must** | 64-bit memory: run time vs Wasmtime (worst) | below 1 | 0.87 | 0.87 | ✅ |
| record | 64-bit memory: run time vs native (mean) | at most 1 | 1.17 | 1.17 | — |
| **must** | Garbage collection: run time vs Wasmtime (worst) | below 1 | 0.63 | 0.62 | ✅ |
| goal | Garbage collection: peak memory vs Wasmtime (worst) | below 1 | 0.51 | 0.51 | ✅ |
| record | Garbage collection: run time vs native (mean) | at most 1 | 0.83 | 0.83 | — |
| goal | Default arena vs original malloc | at most 0.90 | 0.91 | 0.92 | ⚠️ not reached yet |
| goal | --fast vs default | at most 0.95 | 0.97 | 0.97 | ⚠️ not reached yet |
| goal | Heap size vs original malloc (worst) | at most 1.50 | 1.45 | 1.45 | ✅ |
| goal | Physical memory per instance (KB) | at most 64 | 3.26 | 3.27 | ✅ |
| goal | Functions translated (%) | at least 100 | 100 | 100 | ✅ |
| goal | Source growth (worst, factor) | at most 8 | 5.46 | 5.46 | ✅ |
| goal | Allocations in the translator (per function) | at most 0.50 | 0.27 | 0.27 | ✅ |
| **must** | Official spec tests failed | at most 0 | 0 | 0 | ✅ |
| record | Official spec tests covered (%) | at least 100 | 97.28 | 97.28 | — |
| **must** | Differences from wasmtime in fuzzing | at most 0 | 0 | 0 | ✅ |
| **must** | Out-of-bounds accesses that trap with `--strict` (%) | at least 100 | 100 | 100 | ✅ |
| record | Run time with `--strict` vs default | at most 1 | 1.57 | 1.58 | — |

## Details

**Compared with wasm2go -pure** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 82.8 / 144.6 / **0.57** | 4.1 / 9.5 / **0.43** | 1051.8 / 1505.1 / **0.70** |
| run md5 | 48.5 / 60.8 / **0.80** | 4.1 / 9.6 / **0.43** | 336.2 / 349.6 / **0.96** |
| run crc32 | 13.9 / 21.3 / **0.65** | 4.1 / 9.5 / **0.43** | 142.6 / 285.5 / **0.50** |
| run blake3 | 46.4 / 56.7 / **0.82** | 4.2 / 9.7 / **0.43** | 533.6 / 638.9 / **0.84** |
| run zstd | 33.6 / 53.8 / **0.63** | 53.6 / 59.8 / **0.90** | 384.6 / 733.2 / **0.52** |
| run json | 85.4 / 121.2 / **0.71** | 42.4 / 53.9 / **0.79** | 956.9 / 1528.4 / **0.63** |
| run json_small | 91.0 / 146.9 / **0.62** | 4.2 / 9.5 / **0.44** | 1169.8 / 2020.3 / **0.58** |
| run sqlite | 95.5 / 126.0 / **0.76** | 7.5 / 13.9 / **0.54** | 1008.3 / 1445.0 / **0.70** |
| run matmul | 6.1 / 253.8 / **0.02** | 5.7 / 11.5 / **0.49** | 89.9 / 2216.1 / **0.04** |
| run dot8 | 3.7 / 158.9 / **0.02** | 5.2 / 11.4 / **0.46** | 47.0 / 925.3 / **0.05** |
| run mandelbrot | 7.6 / 193.3 / **0.04** | 5.3 / 11.2 / **0.48** | 44.8 / 769.5 / **0.06** |
| run chacha20 | 7.7 / 397.8 / **0.02** | 5.7 / 11.4 / **0.50** | 46.3 / 1143.7 / **0.04** |
| run lines | 6.9 / 252.3 / **0.03** | 5.5 / 11.4 / **0.49** | 85.1 / 1171.1 / **0.07** |
| run blend | 25.7 / 1361.2 / **0.02** | 5.7 / 11.3 / **0.50** | 173.7 / 3454.2 / **0.05** |
| run mesh | 13.9 / 390.5 / **0.04** | 5.7 / 11.5 / **0.50** | 123.7 / 2063.0 / **0.06** |
| translate zstd | 4.0 / 406.2 / **0.01** | 4.2 / 37.2 / **0.11** | 18.1 / 4281.4 / **0.00** |
| translate cjson | 3.4 / 556.0 / **0.01** | 3.9 / 49.3 / **0.08** | 14.0 / 6071.7 / **0.00** |
| translate sqlite | 12.2 / 6209.0 / **0.00** | 9.0 / 483.7 / **0.02** | 243.3 / 68618.1 / **0.00** |
| translate + build zstd | 2634.7 / 1264.8 / **2.08** | 294.5 / 145.9 / **2.02** | — |

**Compared with wasm2go default** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 82.8 / 145.0 / **0.57** | 4.1 / 10.3 / **0.40** | 1051.8 / 1507.8 / **0.70** |
| run md5 | 48.5 / 60.8 / **0.80** | 4.1 / 10.3 / **0.40** | 336.2 / 349.6 / **0.96** |
| run crc32 | 13.9 / 21.3 / **0.65** | 4.1 / 10.5 / **0.40** | 142.6 / 285.6 / **0.50** |
| run blake3 | 46.4 / 57.6 / **0.81** | 4.2 / 10.5 / **0.40** | 533.6 / 646.8 / **0.83** |
| run zstd | 33.6 / 54.7 / **0.61** | 53.6 / 60.8 / **0.88** | 384.6 / 740.5 / **0.52** |
| run json | 85.4 / 138.7 / **0.62** | 42.4 / 54.4 / **0.78** | 956.9 / 1633.7 / **0.59** |
| run json_small | 91.0 / 164.5 / **0.55** | 4.2 / 10.4 / **0.40** | 1169.8 / 2137.8 / **0.55** |
| run sqlite | 95.5 / 143.1 / **0.67** | 7.5 / 13.7 / **0.55** | 1008.3 / 1538.9 / **0.66** |
| run matmul | 6.1 / 20.5 / **0.30** | 5.7 / 12.1 / **0.47** | 89.9 / 369.5 / **0.24** |
| run dot8 | 3.7 / 16.7 / **0.22** | 5.2 / 12.1 / **0.43** | 47.0 / 192.9 / **0.24** |
| run mandelbrot | 7.6 / 31.1 / **0.25** | 5.3 / 11.9 / **0.45** | 44.8 / 310.1 / **0.14** |
| run chacha20 | 7.7 / 43.6 / **0.18** | 5.7 / 12.1 / **0.47** | 46.3 / 368.5 / **0.13** |
| run lines | 6.9 / 37.7 / **0.18** | 5.5 / 11.9 / **0.47** | 85.1 / 429.7 / **0.20** |
| run blend | 25.7 / 99.7 / **0.26** | 5.7 / 11.9 / **0.48** | 173.7 / 711.1 / **0.24** |
| run mesh | 13.9 / 75.2 / **0.18** | 5.7 / 12.0 / **0.48** | 123.7 / 843.7 / **0.15** |
| translate zstd | 4.0 / 2874.4 / **0.00** | 4.2 / 156.5 / **0.03** | 18.1 / 31045.4 / **0.00** |
| translate cjson | 3.4 / 8142.0 / **0.00** | 3.9 / 401.8 / **0.01** | 14.0 / 98670.4 / **0.00** |
| translate sqlite | 12.2 / 44427.8 / **0.00** | 9.0 / 1522.3 / **0.01** | 243.3 / 571910.9 / **0.00** |
| translate + build zstd | 2634.7 / 3158.5 / **0.83** | 294.5 / 157.0 / **1.88** | — |

| Run | Time, ms (blood / WAVM / Wasmer / Wasmtime / native) | Million instructions (blood / WAVM / Wasmer / Wasmtime / native) | Peak, MB (blood / WAVM / Wasmer / Wasmtime / native) |
|---|---|---|---|
| sha256 | 82.8 / 96.9 / 86.3 / 137.1 / 84.1 | 1051.8 / 1044.1 / 1081.6 / 1432.2 / 1007.7 | 4.1 / 45.6 / 17.8 / 16.8 / 1.3 |
| md5 | 48.5 / 48.7 / 68.1 / 61.2 / 48.4 | 336.2 / 335.9 / 340.8 / 349.1 / 319.9 | 4.1 / 45.5 / 17.8 / 16.9 / 1.3 |
| crc32 | 13.9 / 14.3 / 16.1 / 16.6 / 14.9 | 142.6 / 156.5 / 202.8 / 278.2 / 151.0 | 4.1 / 45.5 / 17.8 / 17.0 / 1.3 |
| blake3 | 46.4 / 48.6 / 47.6 / 49.6 / 45.4 | 533.6 / 551.2 / 535.4 / 578.8 / 522.0 | 4.2 / 45.6 / 17.8 / 16.9 / 1.3 |
| zstd | 33.6 / 37.4 / 43.4 / 43.1 / 23.1 | 384.6 / 419.2 / 524.6 / 538.1 / 245.0 | 53.6 / 93.7 / 61.1 / 60.2 / 43.2 |
| json | 85.4 / 97.8 / 97.5 / 120.3 / 106.4 | 956.9 / 1123.2 / 1143.0 / 1414.8 / 1030.8 | 42.4 / 90.5 / 61.9 / 60.6 / 51.6 |
| json_small | 91.0 / 121.4 / 132.4 / 146.2 / 88.8 | 1169.8 / 1583.5 / 1699.6 / 1901.9 / 1216.7 | 4.2 / 46.5 / 18.4 / 17.1 / 1.4 |
| sqlite | 95.5 / 96.9 / 102.6 / 125.8 / — | 1008.3 / 1036.8 / 1094.6 / 1266.5 / — | 7.5 / 81.2 / 33.0 / 22.3 / — |
| matmul | 6.1 / 6.1 / 6.1 / 6.9 / 5.8 | 89.9 / 96.8 / 89.9 / 122.1 / 76.9 | 5.7 / 47.2 / 19.6 / 18.4 / 4.9 |
| dot8 | 3.7 / 10.6 / 30.0 / 9.6 / 5.7 | 47.0 / 80.9 / 106.3 / 93.7 / 49.9 | 5.2 / 47.3 / 19.6 / 18.4 / 4.9 |
| mandelbrot | 7.6 / 9.5 / 16.6 / 9.3 / 7.5 | 44.8 / 57.9 / 73.6 / 47.7 / 42.2 | 5.3 / 47.0 / 19.3 / 18.2 / 4.8 |
| chacha20 | 7.7 / 7.3 / 14.5 / 11.2 / 9.7 | 46.3 / 39.8 / 90.6 / 69.3 / 46.5 | 5.7 / 47.2 / 19.6 / 18.4 / 4.9 |
| lines | 6.9 / 8.7 / 212.1 / 16.4 / 8.7 | 85.1 / 93.7 / 1473.6 / 145.2 / 93.1 | 5.5 / 47.1 / 19.5 / 18.5 / 4.9 |
| blend | 25.7 / 32.8 / 52.9 / 44.1 / 17.5 | 173.7 / 222.8 / 291.6 / 324.4 / 114.7 | 5.7 / 47.3 / 19.6 / 18.6 / 4.9 |
| mesh | 13.9 / 14.0 / 75.1 / 14.2 / 9.8 | 123.7 / 145.6 / 637.0 / 131.0 / 101.1 | 5.7 / 47.3 / 19.6 / 18.5 / 4.9 |
| parser | 10.7 / — / 15.8 / 18.2 / 8.9 | 111.9 / — / 167.9 / 171.0 / 87.8 | 4.5 / — / 19.7 / 17.6 / 3.9 |
| parser_errors | 5.9 / — / 354.7 / 32.0 / 91.4 | 62.1 / — / 4412.4 / 339.1 / 1211.6 | 4.5 / — / 85.3 / 17.7 / 4.0 |
| interpreter | 26.9 / — / 30.0 / 90.7 / 22.8 | 250.2 / — / 368.6 / 553.5 / 132.0 | 4.2 / — / 18.0 / 17.1 / 1.5 |
| lexer | 29.0 / — / 32.7 / 37.7 / 28.4 | 143.9 / — / 169.4 / 243.0 / 140.9 | 4.0 / — / 17.9 / 17.1 / 1.4 |
| tree | 64.9 / — / — / 74.5 / 62.8 | 85.4 / — / — / 131.6 / 52.5 | 11.4 / — / — / 24.2 / 8.6 |
| routes | 16.9 / — / — / 20.1 / 12.8 | 72.8 / — / — / 114.4 / 34.4 | 9.5 / — / — / 22.1 / 6.7 |
| trees | 16.9 / — / — / 27.2 / 56.8 | 212.7 / — / — / 338.4 / 805.3 | 8.8 / — / — / 33.6 / 3.4 |
| formulas | 14.2 / — / — / 68.5 / 8.5 | 143.2 / — / — / 778.3 / 51.0 | 6.7 / — / — / 17.6 / 1.4 |
| words | 17.6 / — / — / 44.2 / 15.1 | 111.0 / — / — / 377.3 / 72.9 | 12.9 / — / — / 25.6 / 10.3 |
| box2d | 4.5 / — / — / 7.2 / — | 41.0 / — / — / 73.2 / — | 6.6 / — / — / 25.0 / — |

**SIMD instructions**: time of one step, and its ratio to others, below 1 is faster

| Loop | blood, ns | Wasmer | Wasmtime | WAVM | wasm2go default | wasm2go -pure |
|---|---:|---:|---:|---:|---:|---:|
| bitwise | 2.33 | 0.02 | 0.80 | **1.32** | 0.32 | 0.04 |
| add_int | 4.68 | 0.66 | 1.00 | 1.00 | 0.63 | 0.07 |
| mul_small | 3.18 | 0.60 | 1.00 | 1.00 | 0.70 | 0.09 |
| mul_i64 | 0.89 | 0.99 | 0.17 | 0.39 | 0.04 | 0.03 |
| saturate | 5.28 | 0.67 | 1.00 | 1.00 | 0.67 | 0.08 |
| abs_neg | 8.81 | 0.33 | 1.00 | 1.00 | 0.77 | 0.08 |
| popcnt | 1.74 | 0.44 | 0.99 | 0.99 | 0.56 | 0.06 |
| avgr | 1.16 | 0.47 | 1.00 | 1.00 | 0.46 | 0.06 |
| minmax_int | 8.80 | 0.55 | 1.00 | 1.00 | 0.76 | 0.07 |
| shift | 14.91 | 0.31 | 0.95 | 1.01 | 0.39 | 0.07 |
| shift_fixed | 6.45 | 0.46 | 1.00 | **1.38** | 0.33 | 0.06 |
| compare_small | 22.57 | 0.36 | 1.01 | 0.70 | 0.91 | 0.09 |
| compare_large | 17.27 | 0.35 | 0.98 | 0.68 | 0.84 | 0.08 |
| compare_float | 3.24 | 0.41 | 0.46 | 0.24 | 0.33 | 0.03 |
| masks | 6.00 | 0.90 | 1.03 | 0.54 | 0.37 | 0.07 |
| shuffle | 0.44 | 0.10 | 0.15 | 0.82 | 0.05 | 0.01 |
| swizzle | 2.33 | 0.06 | 1.00 | 1.00 | 0.38 | 0.06 |
| extend | 2.57 | 0.53 | 0.69 | 1.00 | 0.50 | 0.02 |
| narrow | 2.65 | 0.42 | 1.00 | **1.13** | 0.50 | 0.05 |
| extmul_small | 2.69 | 0.40 | 0.95 | 0.80 | 0.52 | 0.03 |
| extmul_large | 1.37 | 0.22 | 0.53 | 0.41 | 0.28 | 0.03 |
| pairwise | 2.83 | 0.96 | **2.14** | **1.20** | **1.13** | 0.05 |
| dot | 4.54 | 0.79 | **1.20** | 0.97 | 0.92 | 0.09 |
| q15mulr | 3.98 | 0.61 | **1.97** | 0.60 | 0.94 | 0.19 |
| arith_f32 | 3.88 | 1.00 | 0.99 | 0.99 | 0.97 | 0.05 |
| arith_f64 | 7.07 | 0.99 | 0.99 | 0.99 | 1.00 | 0.09 |
| muladd_f32 | 2.04 | 0.62 | 0.97 | 0.97 | 0.57 | 0.05 |
| minmax_f32 | 2.98 | 0.30 | **2.98** | 0.12 | **1.81** | 0.08 |
| minmax_f64 | 2.97 | 0.58 | **2.97** | 0.23 | **1.80** | 0.08 |
| pminmax | 1.84 | 0.72 | 1.04 | 0.20 | 0.40 | 0.04 |
| round | 2.95 | 0.91 | 0.99 | 1.00 | 0.77 | 0.04 |
| nearest | 2.28 | **1.92** | **2.17** | **2.07** | 1.01 | 0.06 |
| to_float | 3.16 | 0.78 | 0.88 | 0.90 | 0.51 | 0.04 |
| to_int | 2.65 | 0.28 | 0.98 | 0.13 | 0.52 | 0.06 |
| load_wide | 2.36 | 0.53 | 0.62 | **1.33** | 0.20 | 0.02 |
| load_one | 3.49 | 0.44 | 0.49 | 0.94 | 0.17 | 0.02 |
| store_lane | 2.33 | 0.32 | 0.41 | 0.48 | 0.20 | 0.06 |
| splat | 3.31 | 0.75 | 1.02 | 0.81 | 0.43 | 0.06 |
| lanes_int | 5.25 | 1.00 | 0.70 | 0.85 | 0.34 | 0.03 |
| lanes_float | 1.36 | 0.53 | 0.77 | 0.84 | 0.14 | 0.01 |
| relaxed_madd_f32 | 1.75 | 0.53 | 0.90 | — | — | — |
| relaxed_madd_f64 | 1.75 | 0.53 | 0.90 | — | — | — |
| relaxed_minmax_f32 | 1.20 | 0.12 | **1.20** | — | — | — |
| relaxed_minmax_f64 | 1.20 | 0.23 | **1.20** | — | — | — |
| relaxed_select | 5.28 | 0.02 | 1.00 | — | — | — |
| relaxed_swizzle | 0.61 | 0.04 | 0.64 | — | — | — |
| relaxed_to_int | 2.28 | 0.27 | 0.79 | — | — | — |
| relaxed_q15mulr | 3.49 | 0.54 | **1.72** | — | — | — |
| relaxed_dot | 0.78 | 0.62 | 0.78 | — | — | — |
| relaxed_dot_add | 0.52 | 0.21 | 0.63 | — | — | — |

**Allowed to be slower**, because Blood itself, not the translation, holds them up (ratio to Wasmer / Wasmtime):

- minmax_f32 (0.30 / 2.98): Blood has no minimum and maximum of lanes in which NaN wins, `fmin` and `fmax` on ARM, so they take comparisons and selections
- minmax_f64 (0.58 / 2.97): the same with lanes of 64 bits
- nearest (1.92 / 2.17): Blood has no rounding to the nearest even number, `frintn` on ARM, so it takes two additions and a selection
- pairwise (0.96 / 2.14): Blood has no addition of neighbouring lanes, `saddlp` and `uaddlp` on ARM, so it takes shifts and an addition
- dot (0.79 / 1.20): Blood has no addition of neighbouring lanes, `addp` on ARM, and LLVM only finds it if another instruction hides the products
- q15mulr (0.61 / 1.97): Blood has no rounded and saturated product of lanes, `sqrdmulh` on ARM, so it takes products of twice the width
- pminmax (0.72 / 1.04): Blood leaves the order of instructions to LLVM, whose choice costs one more copy of a register in each round. **Not slower any more**
- relaxed_minmax_f32 (0.12 / 1.20): for the same reason as minmax_f32
- relaxed_minmax_f64 (0.23 / 1.20): for the same reason as minmax_f32
- relaxed_q15mulr (0.54 / 1.72): for the same reason as q15mulr

**The converter**, by number of threads (time, ms / peak, MB / million instructions)

| Module | 1 | 2 | 4 |
|---|---|---|---|
| sqlite | 30.8 / 6.2 / 241.8 | 17.1 / 7.6 / 242.8 | 12.1 / 9.0 / 243.3 |
| esbuild | 447.9 / 39.1 / 4435.4 | 235.4 / 45.1 / 4437.9 | 143.5 / 51.7 / 4439.6 |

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
| `simd.covered` | SIMD programs and loops | Number of programs and loops that the KPIs for SIMD cover. When it changes, these KPIs are not compared with the previous commit |
| `loop.counted` | SIMD instructions that Blood does not hold up | Number of loops, of 50, that have to be at least as fast as in Wasmer and Wasmtime. Blood itself holds up the others; the report names them, and they are part of the means |
| `simd.wasmer.time.mean` | SIMD: run time vs Wasmer (mean) | Geometric mean of the time ratios of the programs that use SIMD: matrices, neural networks, fractals, encryption, text, pixels and meshes |
| `simd.wasmer.time.worst` | SIMD: run time vs Wasmer (worst) | Worst time ratio among the same programs. 2% are allowed because the inner loop of `matmul` keeps the processor as busy as it can be, with the same instructions as Wasmer's, so there can only be a tie |
| `simd.wasmtime.time.mean` | SIMD: run time vs Wasmtime (mean) | Geometric mean of the time ratios of the programs that use SIMD: matrices, neural networks, fractals, encryption, text, pixels and meshes |
| `simd.wasmtime.time.worst` | SIMD: run time vs Wasmtime (worst) | Worst time ratio among the same programs. 2% are allowed because the inner loop of `matmul` keeps the processor as busy as it can be, with the same instructions as Wasmer's, so there can only be a tie |
| `simd.go.time.worst` | SIMD: run time vs wasm2go (worst) | Worst time ratio among the programs that use SIMD: matrices, neural networks, fractals, encryption, text, pixels and meshes |
| `simd.goasm.time.worst` | SIMD: run time vs wasm2go default (worst) | Worst time ratio among the programs that use SIMD: matrices, neural networks, fractals, encryption, text, pixels and meshes |
| `simd.go.memory.worst` | SIMD: peak memory vs wasm2go (worst) | Worst ratio of the maximum RSS for the same programs |
| `simd.goasm.memory.worst` | SIMD: peak memory vs wasm2go default (worst) | Worst ratio of the maximum RSS for the same programs |
| `loop.wasmer.mean` | SIMD instructions vs Wasmer (mean) | Geometric mean of the time ratios of loops that each repeat one kind of SIMD instruction. Together, they have all 256 |
| `loop.wasmtime.mean` | SIMD instructions vs Wasmtime (mean) | Geometric mean of the time ratios of loops that each repeat one kind of SIMD instruction. Together, they have all 256 |
| `loop.slower` | SIMD instructions slower than in Wasmer or Wasmtime | Number of these loops that take over 5% longer than in one of the two, without those that Blood itself holds up; the report names them. Where all of them use the same instruction of the processor, there can only be a tie |
| `simd.wavm.mean` | SIMD: run time vs WAVM (mean) | Geometric mean of the time ratios of the programs that use SIMD |
| `loop.wavm.mean` | SIMD instructions vs WAVM (mean) | Geometric mean of the time ratios of the loops |
| `loop.goasm.mean` | SIMD instructions vs wasm2go default (mean) | Geometric mean of the time ratios of the loops |
| `simd.native.mean` | SIMD: run time vs native (mean) | Ratio to the same C source built with `clang -O3`, which may use instructions that WebAssembly does not have |
| `throw.wasmer.time.worst` | Exceptions: run time vs Wasmer (worst) | Worst time ratio of a parser in C++ with exceptions, once for lines without mistakes and once for lines most of which have some |
| `throw.wasmtime.time.worst` | Exceptions: run time vs Wasmtime (worst) | Worst time ratio of the same two |
| `throw.native.mean` | Exceptions: run time vs native (mean) | Geometric mean of the ratios to the same C++ source built with `clang++ -O3`, where throwing is slow because it searches the stack for the handler |
| `tail.wasmer.time.worst` | Tail calls: run time vs Wasmer (worst) | Worst time ratio of two programs in C: an interpreter with a function for each instruction, and a lexer with one for each state |
| `tail.wasmtime.time.worst` | Tail calls: run time vs Wasmtime (worst) | Worst time ratio of the same two |
| `tail.native.mean` | Tail calls: run time vs native (mean) | Geometric mean of the ratios to the same C source built with `clang -O3` |
| `wide.wasmtime.time.worst` | 64-bit memory: run time vs Wasmtime (worst) | Worst time ratio of two programs in C: an index in a tree with pointers, and the shortest ways through a graph in arrays. Wasmer has no 64-bit memory |
| `wide.native.mean` | 64-bit memory: run time vs native (mean) | Geometric mean of the ratios to the same C source built with `clang -O3` |
| `object.wasmtime.time.worst` | Garbage collection: run time vs Wasmtime (worst) | Worst time ratio of four programs: binary trees that live shortly, formulas as objects with methods, a hash table with strings, and Box2D, a physics engine in Java. Wasmer has no garbage collection |
| `object.wasmtime.memory.worst` | Garbage collection: peak memory vs Wasmtime (worst) | Worst ratio of the resident memory of the same four |
| `object.native.mean` | Garbage collection: run time vs native (mean) | Geometric mean of the ratios to the first three in C, built with `clang -O3`, which give memory back by hand |
| `alloc.default` | Default arena vs original malloc | Time ratio for cJSON (geometric mean of one 6 MB document and 20,000 documents of 1 KB) |
| `alloc.fast` | --fast vs default | As above. Close to 1, --fast is not worth its risks |
| `heap.worst` | Heap size vs original malloc (worst) | Ratio of the largest number of linear memory pages in four patterns: random, with long-lived blocks, changing sizes, JSON |
| `instance.kb` | Physical memory per instance (KB) | Growth of the RSS per instance from 1024 to 3072 zstd instances |
| `convert.covered` | Functions translated (%) | Of all functions in esbuild 0.28.2 |
| `convert.growth` | Source growth (worst, factor) | Generated code ÷ Wasm, for zstd, cJSON, SQLite and esbuild |
| `convert.allocations` | Allocations in the translator (per function) | Heap allocations while translating esbuild on one thread ÷ number of functions |
| `spec` | Official spec tests failed | Assertions of the official WebAssembly 3.0 tests with an unexpected result, in total for `--strict`, no options, `--restructure` and `--state-machines`. Does not count where the default differs from the specification on purpose (out-of-bounds accesses and the bits of a NaN) |
| `spec.coverage` | Official spec tests covered (%) | Share of all assertions that ran and passed (`--strict`). The others need unsupported features, link modules or test the text format |
| `fuzz` | Differences from wasmtime in fuzzing | Calls the functions of 240 random modules, a third of them from wasm-smith, and counts differences from wasmtime in results, traps and the whole memory. Total for the same four modes as the spec tests. The modules change with every commit |
| `strict` | Out-of-bounds accesses that trap with `--strict` (%) | Share of the out-of-bounds memory accesses in the official spec tests that trapped |
| `strict.time` | Run time with `--strict` vs default | Time ratio for zstd and cJSON with a 6 MB document (geometric mean) |
