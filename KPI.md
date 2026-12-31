# KPIs (2ac42d9)

| Kind | KPI | Limit | Before | Now | Verdict |
|---|---|---|---|---|---|
| record | Workloads | at least 8 | 8 | 8 | — |
| record | Processor of the host | at least 0 | 3401 | 3460 | — |
| **must** | Wrong results | at most 0 | 0 | 0 | ✅ |
| **must** | Run time vs wasm2go (worst) | below 1 | 0.82 | 0.82 | ✅ |
| **must** | Peak memory at run time vs wasm2go (worst) | below 1 | 0.90 | 0.90 | ✅ |
| **must** | Translation time vs wasm2go (worst) | below 1 | 0.01 | 0.01 | ✅ |
| **must** | Peak memory of translation vs wasm2go (worst) | below 1 | 0.11 | 0.12 | ✅ |
| record | Translate + build time vs wasm2go | below 1 | 2.08 | 2.02 | — |
| record | Peak memory of translate + build vs wasm2go | below 1 | 2.02 | 2.00 | — |
| **must** | Memory growth over repetitions | at most 0 | 0 | 0 | ✅ |
| goal | Run time vs wasm2go (mean) | at most 0.80 | 0.76 | 0.76 | ✅ |
| goal | Peak memory at run time vs wasm2go (mean) | at most 0.70 | 0.52 | 0.52 | ✅ |
| goal | Instructions vs wasm2go (worst) | at most 1 | 0.96 | 0.96 | ✅ |
| goal | Instructions vs wasm2go (mean) | at most 0.80 | 0.66 | 0.66 | ✅ |
| **must** | Run time vs wasm2go default (worst) | below 1 | 0.81 | 0.81 | ✅ |
| **must** | Peak memory at run time vs wasm2go default (worst) | below 1 | 0.88 | 0.88 | ✅ |
| **must** | Translation time vs wasm2go default (worst) | below 1 | 0.00 | 0.00 | ✅ |
| **must** | Peak memory of translation vs wasm2go default (worst) | below 1 | 0.03 | 0.03 | ✅ |
| record | Translate + build time vs wasm2go default | below 1 | 0.83 | 0.79 | — |
| record | Peak memory of translate + build vs wasm2go default | below 1 | 1.88 | 1.78 | — |
| goal | Run time vs wasm2go default (mean) | at most 0.80 | 0.71 | 0.71 | ✅ |
| goal | Instructions vs wasm2go default (mean) | at most 0.80 | 0.65 | 0.65 | ✅ |
| goal | Run time vs WAVM (mean) | at most 1 | 0.95 | 0.95 | ✅ |
| goal | Run time vs WAVM (worst) | at most 1 | 1.02 | 1.03 | ⚠️ not reached yet |
| goal | Instructions vs WAVM (mean) | at most 1 | 0.92 | 0.92 | ✅ |
| goal | Run time vs Wasmer (mean) | at most 0.90 | 0.87 | 0.88 | ✅ |
| goal | Run time vs Wasmer (worst) | at most 1 | 0.99 | 0.99 | ✅ |
| goal | Instructions vs Wasmer (mean) | at most 0.90 | 0.85 | 0.85 | ✅ |
| goal | Run time vs Wasmtime (mean) | at most 0.80 | 0.79 | 0.79 | ✅ |
| goal | Run time vs Wasmtime (worst) | at most 1 | 0.99 | 1.01 | ⚠️ not reached yet |
| goal | Instructions vs Wasmtime (mean) | at most 0.80 | 0.73 | 0.73 | ✅ |
| record | Run time vs native (mean) | at most 1 | 1.04 | 1.04 | — |
| record | SIMD programs and loops | at least 57 | 57 | 57 | — |
| record | SIMD instructions that Blood does not hold up | at least 50 | 40 | 40 | — |
| **must** | SIMD: run time vs Wasmer (mean) | below 1 | 0.27 | 0.27 | ✅ |
| **must** | SIMD: run time vs Wasmer (worst) | at most 1.02 | 1.00 | 1.00 | ✅ |
| **must** | SIMD: run time vs Wasmtime (mean) | below 1 | 0.74 | 0.74 | ✅ |
| **must** | SIMD: run time vs Wasmtime (worst) | at most 1.02 | 0.98 | 0.98 | ✅ |
| **must** | SIMD: run time vs wasm2go (worst) | below 1 | 0.07 | 0.07 | ✅ |
| **must** | SIMD: run time vs wasm2go default (worst) | below 1 | 0.45 | 0.45 | ✅ |
| **must** | SIMD: peak memory vs wasm2go (worst) | below 1 | 0.50 | 0.51 | ✅ |
| **must** | SIMD: peak memory vs wasm2go default (worst) | below 1 | 0.48 | 0.48 | ✅ |
| **must** | SIMD instructions vs Wasmer (mean) | below 1 | 0.38 | 0.38 | ✅ |
| **must** | SIMD instructions vs Wasmtime (mean) | below 1 | 0.94 | 0.94 | ✅ |
| **must** | SIMD instructions slower than in Wasmer or Wasmtime | at most 0 | 0 | 0 | ✅ |
| goal | SIMD: run time vs WAVM (mean) | at most 1 | 0.81 | 0.81 | ✅ |
| goal | SIMD instructions vs WAVM (mean) | at most 1 | 0.76 | 0.76 | ✅ |
| goal | SIMD instructions vs wasm2go default (mean) | at most 1 | 0.47 | 0.47 | ✅ |
| record | SIMD: run time vs native (mean) | at most 1 | 0.98 | 0.98 | — |
| **must** | Exceptions: run time vs Wasmer (worst) | below 1 | 0.70 | 0.71 | ✅ |
| **must** | Exceptions: run time vs Wasmtime (worst) | below 1 | 0.57 | 0.57 | ✅ |
| record | Exceptions: run time vs native (mean) | at most 1 | 0.27 | 0.27 | — |
| **must** | Tail calls: run time vs Wasmer (worst) | below 1 | 0.98 | 0.98 | ✅ |
| **must** | Tail calls: run time vs Wasmtime (worst) | below 1 | 0.81 | 0.81 | ✅ |
| record | Tail calls: run time vs native (mean) | at most 1 | 1.04 | 1.06 | — |
| **must** | 64-bit memory: run time vs Wasmtime (worst) | below 1 | 0.82 | 0.82 | ✅ |
| record | 64-bit memory: run time vs native (mean) | at most 1 | 1.18 | 1.17 | — |
| **must** | Garbage collection: run time vs Wasmtime (worst) | below 1 | 0.66 | 0.66 | ✅ |
| goal | Garbage collection: peak memory vs Wasmtime (worst) | below 1 | 0.51 | 0.51 | ✅ |
| record | Garbage collection: run time vs native (mean) | at most 1 | 0.81 | 0.80 | — |
| goal | Default arena vs original malloc | at most 0.90 | 0.92 | 0.92 | ⚠️ not reached yet |
| goal | --fast vs default | at most 0.95 | 0.97 | 0.98 | ⚠️ not reached yet |
| goal | Heap size vs original malloc (worst) | at most 1.50 | 1.45 | 1.45 | ✅ |
| goal | Physical memory per instance (KB) | at most 64 | 3.23 | 3.26 | ✅ |
| goal | Functions translated (%) | at least 100 | 100 | 100 | ✅ |
| goal | Source growth (worst, factor) | at most 8 | 5.46 | 5.46 | ✅ |
| goal | Allocations in the translator (per function) | at most 0.50 | 0.27 | 0.27 | ✅ |
| **must** | Official spec tests failed | at most 0 | 0 | 0 | ✅ |
| record | Official spec tests covered (%) | at least 100 | 97.28 | 97.29 | — |
| **must** | Differences from wasmtime in fuzzing | at most 0 | 0 | 0 | ✅ |
| **must** | Out-of-bounds accesses that trap with `--strict` (%) | at least 100 | 100 | 100 | ✅ |
| record | Run time with `--strict` vs default | at most 1 | 1.36 | 1.36 | — |

## Details

**Compared with wasm2go -pure** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 71.8 / 112.2 / **0.64** | 4.2 / 9.5 / **0.45** | 1051.8 / 1505.1 / **0.70** |
| run md5 | 52.2 / 64.7 / **0.81** | 4.0 / 9.6 / **0.42** | 336.2 / 349.6 / **0.96** |
| run crc32 | 15.0 / 18.4 / **0.82** | 4.1 / 9.6 / **0.43** | 142.6 / 285.6 / **0.50** |
| run blake3 | 37.9 / 47.2 / **0.80** | 4.2 / 9.7 / **0.43** | 533.6 / 638.9 / **0.84** |
| run zstd | 27.8 / 35.0 / **0.79** | 53.6 / 59.8 / **0.90** | 384.6 / 733.2 / **0.52** |
| run json | 67.1 / 89.8 / **0.75** | 42.5 / 53.9 / **0.79** | 956.9 / 1528.4 / **0.63** |
| run json_small | 70.0 / 99.8 / **0.70** | 4.0 / 9.4 / **0.43** | 1169.8 / 2020.3 / **0.58** |
| run sqlite | 72.4 / 87.7 / **0.82** | 7.5 / 13.8 / **0.54** | 1008.3 / 1445.1 / **0.70** |
| run matmul | 6.4 / 202.2 / **0.03** | 5.6 / 11.3 / **0.50** | 89.9 / 2216.1 / **0.04** |
| run dot8 | 4.0 / 120.2 / **0.03** | 5.6 / 11.2 / **0.50** | 47.0 / 925.3 / **0.05** |
| run mandelbrot | 8.3 / 117.6 / **0.07** | 5.3 / 11.1 / **0.48** | 44.8 / 769.4 / **0.06** |
| run chacha20 | 7.2 / 305.9 / **0.02** | 5.7 / 11.4 / **0.50** | 46.3 / 1143.7 / **0.04** |
| run lines | 7.1 / 149.9 / **0.05** | 5.5 / 11.2 / **0.49** | 85.1 / 1171.1 / **0.07** |
| run blend | 27.4 / 831.6 / **0.03** | 5.7 / 11.3 / **0.51** | 173.7 / 3454.0 / **0.05** |
| run mesh | 13.4 / 244.5 / **0.05** | 5.7 / 11.5 / **0.50** | 123.7 / 2062.9 / **0.06** |
| translate zstd | 2.7 / 302.8 / **0.01** | 4.3 / 36.4 / **0.12** | 18.1 / 4306.4 / **0.00** |
| translate cjson | 2.4 / 411.1 / **0.01** | 3.9 / 53.0 / **0.07** | 14.0 / 6023.7 / **0.00** |
| translate sqlite | 10.3 / 4613.7 / **0.00** | 9.3 / 403.8 / **0.02** | 243.6 / 68291.3 / **0.00** |
| translate + build zstd | 1765.5 / 873.7 / **2.02** | 283.8 / 141.6 / **2.00** | — |

**Compared with wasm2go default** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 71.8 / 113.1 / **0.63** | 4.2 / 10.5 / **0.40** | 1051.8 / 1507.7 / **0.70** |
| run md5 | 52.2 / 64.8 / **0.81** | 4.0 / 10.4 / **0.39** | 336.2 / 349.6 / **0.96** |
| run crc32 | 15.0 / 18.5 / **0.81** | 4.1 / 10.5 / **0.39** | 142.6 / 285.5 / **0.50** |
| run blake3 | 37.9 / 48.3 / **0.78** | 4.2 / 10.5 / **0.40** | 533.6 / 646.7 / **0.83** |
| run zstd | 27.8 / 35.7 / **0.78** | 53.6 / 61.0 / **0.88** | 384.6 / 740.5 / **0.52** |
| run json | 67.1 / 107.4 / **0.62** | 42.5 / 54.5 / **0.78** | 956.9 / 1633.7 / **0.59** |
| run json_small | 70.0 / 115.2 / **0.61** | 4.0 / 10.4 / **0.39** | 1169.8 / 2137.8 / **0.55** |
| run sqlite | 72.4 / 104.4 / **0.69** | 7.5 / 13.9 / **0.54** | 1008.3 / 1538.9 / **0.66** |
| run matmul | 6.4 / 14.1 / **0.45** | 5.6 / 12.0 / **0.47** | 89.9 / 369.5 / **0.24** |
| run dot8 | 4.0 / 18.3 / **0.22** | 5.6 / 12.0 / **0.47** | 47.0 / 192.8 / **0.24** |
| run mandelbrot | 8.3 / 35.6 / **0.23** | 5.3 / 11.7 / **0.46** | 44.8 / 310.1 / **0.14** |
| run chacha20 | 7.2 / 39.1 / **0.19** | 5.7 / 12.1 / **0.47** | 46.3 / 368.5 / **0.13** |
| run lines | 7.1 / 24.5 / **0.29** | 5.5 / 11.9 / **0.46** | 85.1 / 429.7 / **0.20** |
| run blend | 27.4 / 96.8 / **0.28** | 5.7 / 12.1 / **0.47** | 173.7 / 711.1 / **0.24** |
| run mesh | 13.4 / 68.4 / **0.20** | 5.7 / 12.0 / **0.48** | 123.7 / 843.7 / **0.15** |
| translate zstd | 2.7 / 2012.9 / **0.00** | 4.3 / 155.5 / **0.03** | 18.1 / 31474.1 / **0.00** |
| translate cjson | 2.4 / 5822.0 / **0.00** | 3.9 / 406.3 / **0.01** | 14.0 / 98868.9 / **0.00** |
| translate sqlite | 10.3 / 32393.9 / **0.00** | 9.3 / 1568.8 / **0.01** | 243.6 / 577158.2 / **0.00** |
| translate + build zstd | 1765.5 / 2228.8 / **0.79** | 283.8 / 159.6 / **1.78** | — |

| Run | Time, ms (blood / WAVM / Wasmer / Wasmtime / native) | Million instructions (blood / WAVM / Wasmer / Wasmtime / native) | Peak, MB (blood / WAVM / Wasmer / Wasmtime / native) |
|---|---|---|---|
| sha256 | 71.8 / 70.9 / 72.7 / 101.6 / 72.8 | 1051.8 / 1038.8 / 1081.6 / 1432.2 / 1007.7 | 4.2 / 45.8 / 17.8 / 16.9 / 1.3 |
| md5 | 52.2 / 52.2 / 72.2 / 64.8 / 51.8 | 336.2 / 336.4 / 340.8 / 349.1 / 319.9 | 4.0 / 45.7 / 17.8 / 16.9 / 1.3 |
| crc32 | 15.0 / 14.7 / 16.2 / 14.9 / 16.8 | 142.6 / 156.5 / 202.8 / 278.2 / 151.0 | 4.1 / 45.6 / 17.8 / 17.0 / 1.3 |
| blake3 | 37.9 / 37.2 / 38.3 / 41.4 / 37.6 | 533.6 / 550.1 / 535.4 / 578.8 / 522.0 | 4.2 / 45.6 / 17.8 / 17.1 / 1.3 |
| zstd | 27.8 / 29.4 / 30.8 / 31.6 / 17.7 | 384.6 / 417.2 / 524.6 / 538.1 / 245.0 | 53.6 / 93.7 / 61.1 / 60.3 / 43.2 |
| json | 67.1 / 77.3 / 76.7 / 93.4 / 79.1 | 956.9 / 1123.8 / 1143.0 / 1414.8 / 1030.8 | 42.5 / 90.4 / 61.8 / 60.5 / 51.6 |
| json_small | 70.0 / 93.3 / 99.8 / 108.7 / 63.0 | 1169.8 / 1583.9 / 1699.6 / 1901.9 / 1216.7 | 4.0 / 46.5 / 18.5 / 17.1 / 1.4 |
| sqlite | 72.4 / 70.8 / 75.7 / 100.4 / — | 1008.3 / 1039.7 / 1094.6 / 1266.5 / — | 7.5 / 84.8 / 33.0 / 22.5 / — |
| matmul | 6.4 / 6.4 / 6.4 / 6.6 / 5.4 | 89.9 / 96.8 / 89.9 / 122.1 / 76.9 | 5.6 / 47.3 / 19.6 / 18.5 / 4.9 |
| dot8 | 4.0 / 10.5 / 32.9 / 8.9 / 6.7 | 47.0 / 80.9 / 106.3 / 93.7 / 49.9 | 5.6 / 47.4 / 19.6 / 18.6 / 4.9 |
| mandelbrot | 8.3 / 10.5 / 18.0 / 9.6 / 8.5 | 44.8 / 57.9 / 73.6 / 47.7 / 42.2 | 5.3 / 47.1 / 19.4 / 18.3 / 4.8 |
| chacha20 | 7.2 / 6.2 / 14.1 / 10.0 / 8.7 | 46.3 / 39.7 / 90.6 / 69.3 / 46.5 | 5.7 / 47.4 / 19.6 / 18.6 / 4.9 |
| lines | 7.1 / 9.0 / 221.2 / 9.6 / 9.0 | 85.1 / 93.7 / 1473.6 / 145.2 / 93.1 | 5.5 / 47.2 / 19.5 / 18.4 / 4.9 |
| blend | 27.4 / 34.7 / 44.6 / 44.9 / 19.5 | 173.7 / 222.8 / 291.6 / 324.4 / 114.7 | 5.7 / 47.4 / 19.6 / 18.5 / 4.9 |
| mesh | 13.4 / 12.9 / 77.7 / 13.7 / 9.6 | 123.7 / 136.5 / 637.0 / 131.0 / 101.1 | 5.7 / 47.4 / 19.6 / 18.4 / 4.9 |
| parser | 8.4 / — / 11.8 / 14.6 / 7.1 | 111.9 / — / 167.9 / 171.0 / 87.8 | 4.5 / — / 19.7 / 17.7 / 3.9 |
| parser_errors | 3.9 / — / 267.1 / 23.6 / 63.5 | 62.1 / — / 4412.4 / 339.1 / 1211.6 | 4.5 / — / 85.3 / 17.7 / 4.0 |
| interpreter | 27.4 / — / 28.0 / 95.9 / 23.6 | 250.2 / — / 368.6 / 553.5 / 132.0 | 4.2 / — / 18.0 / 17.2 / 1.6 |
| lexer | 22.5 / — / 24.8 / 27.6 / 23.3 | 143.9 / — / 169.4 / 243.0 / 140.9 | 4.0 / — / 17.9 / 17.2 / 1.4 |
| tree | 41.2 / — / — / 50.2 / 38.0 | 85.4 / — / — / 131.6 / 52.5 | 11.2 / — / — / 24.2 / 8.6 |
| routes | 12.4 / — / — / 15.1 / 9.8 | 72.8 / — / — / 114.4 / 34.4 | 9.4 / — / — / 22.1 / 6.7 |
| trees | 13.4 / — / — / 22.3 / 42.1 | 212.7 / — / — / 338.4 / 805.3 | 8.8 / — / — / 33.6 / 3.4 |
| formulas | 10.0 / — / — / 55.0 / 7.2 | 143.2 / — / — / 778.3 / 51.0 | 6.7 / — / — / 17.6 / 1.4 |
| words | 12.0 / — / — / 33.6 / 10.2 | 111.0 / — / — / 377.3 / 72.9 | 12.9 / — / — / 25.5 / 10.3 |
| box2d | 3.7 / — / — / 5.6 / — | 41.0 / — / — / 73.2 / — | 6.5 / — / — / 25.2 / — |

**SIMD instructions**: time of one step, and its ratio to others, below 1 is faster

| Loop | blood, ns | Wasmer | Wasmtime | WAVM | wasm2go default | wasm2go -pure |
|---|---:|---:|---:|---:|---:|---:|
| bitwise | 2.45 | 0.02 | 0.80 | **1.34** | 0.31 | 0.07 |
| add_int | 4.95 | 0.63 | 1.00 | 1.00 | 0.63 | 0.10 |
| mul_small | 3.34 | 0.57 | 1.00 | 1.00 | 0.68 | 0.16 |
| mul_i64 | 0.93 | 1.00 | 0.16 | 0.38 | 0.04 | 0.05 |
| saturate | 5.57 | 0.67 | 1.00 | 1.00 | 0.62 | 0.10 |
| abs_neg | 9.33 | 0.31 | 1.00 | 1.00 | 0.76 | 0.10 |
| popcnt | 1.84 | 0.43 | 1.00 | 1.00 | 0.54 | 0.09 |
| avgr | 1.21 | 0.47 | 1.00 | 1.00 | 0.42 | 0.07 |
| minmax_int | 9.32 | 0.54 | 1.00 | 1.00 | 0.77 | 0.10 |
| shift | 15.70 | 0.31 | 0.92 | 1.00 | 0.37 | 0.10 |
| shift_fixed | 6.24 | 0.40 | 1.00 | **1.44** | 0.29 | 0.09 |
| compare_small | 23.90 | 0.34 | 1.00 | 1.01 | 0.87 | 0.10 |
| compare_large | 18.40 | 0.33 | 0.98 | 0.95 | 0.83 | 0.10 |
| compare_float | 3.44 | 0.46 | 0.46 | 0.26 | 0.32 | 0.04 |
| masks | 5.72 | 0.80 | 0.91 | 0.51 | 0.42 | 0.13 |
| shuffle | 0.48 | 0.10 | 0.15 | 1.01 | 0.05 | 0.01 |
| swizzle | 2.44 | 0.06 | 0.99 | 1.00 | 0.37 | 0.09 |
| extend | 2.52 | 0.44 | 0.70 | 0.98 | 0.43 | 0.03 |
| narrow | 2.59 | 0.38 | 0.84 | **1.24** | 0.47 | 0.07 |
| extmul_small | 2.83 | 0.40 | 1.01 | 0.78 | 0.50 | 0.05 |
| extmul_large | 1.42 | 0.21 | 0.52 | 0.41 | 0.26 | 0.04 |
| pairwise | 2.92 | 0.92 | **2.34** | **1.18** | 1.02 | 0.09 |
| dot | 4.80 | 0.78 | **1.19** | 0.98 | 0.88 | 0.19 |
| q15mulr | 4.23 | 0.59 | **2.01** | 0.62 | 0.90 | 0.24 |
| arith_f32 | 2.50 | 1.00 | 1.00 | 1.00 | 0.97 | 0.05 |
| arith_f64 | 1.60 | 0.91 | 0.89 | 0.89 | 0.62 | 0.03 |
| muladd_f32 | 2.13 | 0.60 | 0.95 | 0.95 | 0.55 | 0.09 |
| minmax_f32 | 3.05 | 0.33 | **3.90** | 0.13 | **2.85** | 0.14 |
| minmax_f64 | 3.05 | 0.61 | **3.90** | 0.25 | **2.87** | 0.14 |
| pminmax | 1.96 | 0.74 | 1.04 | 0.21 | 0.45 | 0.07 |
| round | 3.13 | 0.87 | 0.91 | **1.11** | 0.77 | 0.07 |
| nearest | 2.42 | **1.94** | **2.22** | **2.10** | 0.93 | 0.11 |
| to_float | 3.39 | 0.77 | 0.84 | 0.98 | 0.49 | 0.07 |
| to_int | 2.80 | 0.28 | 1.00 | 0.12 | 0.50 | 0.08 |
| load_wide | 2.03 | 0.54 | 0.52 | **1.10** | 0.21 | 0.03 |
| load_one | 3.64 | 0.42 | 0.49 | **1.15** | 0.24 | 0.04 |
| store_lane | 2.45 | 0.29 | 0.40 | 0.43 | 0.19 | 0.06 |
| splat | 3.34 | 0.68 | 0.98 | 0.92 | 0.42 | 0.09 |
| lanes_int | 5.57 | 0.92 | 0.67 | 0.82 | 0.33 | 0.04 |
| lanes_float | 1.43 | 0.51 | 0.76 | 0.83 | 0.18 | 0.02 |
| relaxed_madd_f32 | 1.84 | 0.51 | 1.00 | — | — | — |
| relaxed_madd_f64 | 1.84 | 0.51 | 1.00 | — | — | — |
| relaxed_minmax_f32 | 1.25 | 0.14 | **1.60** | — | — | — |
| relaxed_minmax_f64 | 1.25 | 0.25 | **1.60** | — | — | — |
| relaxed_select | 5.57 | 0.02 | 1.00 | — | — | — |
| relaxed_swizzle | 0.62 | 0.03 | 0.79 | — | — | — |
| relaxed_to_int | 2.27 | 0.26 | 0.77 | — | — | — |
| relaxed_q15mulr | 3.56 | 0.50 | **1.69** | — | — | — |
| relaxed_dot | 0.78 | 0.58 | 1.00 | — | — | — |
| relaxed_dot_add | 0.51 | 0.19 | 1.05 | — | — | — |

**Allowed to be slower**, because Blood itself, not the translation, holds them up (ratio to Wasmer / Wasmtime):

- minmax_f32 (0.33 / 3.90): Blood has no minimum and maximum of lanes in which NaN wins, `fmin` and `fmax` on ARM, so they take comparisons and selections
- minmax_f64 (0.61 / 3.90): the same with lanes of 64 bits
- nearest (1.94 / 2.22): Blood has no rounding to the nearest even number, `frintn` on ARM, so it takes two additions and a selection
- pairwise (0.92 / 2.34): Blood has no addition of neighbouring lanes, `saddlp` and `uaddlp` on ARM, so it takes shifts and an addition
- dot (0.78 / 1.19): Blood has no addition of neighbouring lanes, `addp` on ARM, and LLVM only finds it if another instruction hides the products
- q15mulr (0.59 / 2.01): Blood has no rounded and saturated product of lanes, `sqrdmulh` on ARM, so it takes products of twice the width
- pminmax (0.74 / 1.04): Blood leaves the order of instructions to LLVM, whose choice costs one more copy of a register in each round. **Not slower any more**
- relaxed_minmax_f32 (0.14 / 1.60): for the same reason as minmax_f32
- relaxed_minmax_f64 (0.25 / 1.60): for the same reason as minmax_f32
- relaxed_q15mulr (0.50 / 1.69): for the same reason as q15mulr

**The converter**, by number of threads (time, ms / peak, MB / million instructions)

| Module | 1 | 2 | 4 |
|---|---|---|---|
| sqlite | 23.6 / 6.2 / 242.1 | 13.2 / 7.7 / 243.0 | 9.1 / 9.6 / 243.7 |
| esbuild | 354.1 / 39.1 / 4438.8 | 185.3 / 45.2 / 4441.3 | 113.0 / 52.5 / 4443.4 |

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
