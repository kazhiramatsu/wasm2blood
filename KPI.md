# KPIs (d5bb029)

| Kind | KPI | Limit | Before | Now | Verdict |
|---|---|---|---|---|---|
| record | Workloads | at least 8 | 8 | 8 | — |
| record | Processor of the host | at least 0 | 3401 | 3401 | — |
| **must** | Wrong results | at most 0 | 0 | 0 | ✅ |
| **must** | Run time vs wasm2go (worst) | below 1 | 0.82 | 0.83 | ✅ |
| **must** | Peak memory at run time vs wasm2go (worst) | below 1 | 0.90 | 0.90 | ✅ |
| **must** | Translation time vs wasm2go (worst) | below 1 | 0.01 | 0.01 | ✅ |
| **must** | Peak memory of translation vs wasm2go (worst) | below 1 | 0.10 | 0.11 | ✅ |
| record | Translate + build time vs wasm2go | below 1 | 2.10 | 2.23 | — |
| record | Peak memory of translate + build vs wasm2go | below 1 | 1.89 | 1.88 | — |
| **must** | Memory growth over repetitions | at most 0 | 0 | 0 | ✅ |
| goal | Run time vs wasm2go (mean) | at most 0.80 | 0.69 | 0.69 | ✅ |
| goal | Peak memory at run time vs wasm2go (mean) | at most 0.70 | 0.52 | 0.52 | ✅ |
| goal | Instructions vs wasm2go (worst) | at most 1 | 0.96 | 0.96 | ✅ |
| goal | Instructions vs wasm2go (mean) | at most 0.80 | 0.66 | 0.66 | ✅ |
| **must** | Run time vs wasm2go default (worst) | below 1 | 0.81 | 0.81 | ✅ |
| **must** | Peak memory at run time vs wasm2go default (worst) | below 1 | 0.88 | 0.88 | ✅ |
| **must** | Translation time vs wasm2go default (worst) | below 1 | 0.00 | 0.00 | ✅ |
| **must** | Peak memory of translation vs wasm2go default (worst) | below 1 | 0.02 | 0.03 | ✅ |
| record | Translate + build time vs wasm2go default | below 1 | 0.83 | 0.90 | — |
| record | Peak memory of translate + build vs wasm2go default | below 1 | 1.86 | 1.82 | — |
| goal | Run time vs wasm2go default (mean) | at most 0.80 | 0.65 | 0.65 | ✅ |
| goal | Instructions vs wasm2go default (mean) | at most 0.80 | 0.64 | 0.64 | ✅ |
| goal | Run time vs WAVM (mean) | at most 1 | 0.90 | 0.90 | ✅ |
| goal | Run time vs WAVM (worst) | at most 1 | 1.00 | 1.00 | ✅ |
| goal | Instructions vs WAVM (mean) | at most 1 | 0.92 | 0.91 | ✅ |
| goal | Run time vs Wasmer (mean) | at most 0.90 | 0.84 | 0.84 | ✅ |
| goal | Run time vs Wasmer (worst) | at most 1 | 0.98 | 0.98 | ✅ |
| goal | Instructions vs Wasmer (mean) | at most 0.90 | 0.84 | 0.84 | ✅ |
| goal | Run time vs Wasmtime (mean) | at most 0.80 | 0.74 | 0.74 | ✅ |
| goal | Run time vs Wasmtime (worst) | at most 1 | 0.94 | 0.94 | ✅ |
| goal | Instructions vs Wasmtime (mean) | at most 0.80 | 0.73 | 0.73 | ✅ |
| record | Run time vs native (mean) | at most 1 | 1.01 | 1.01 | — |
| record | SIMD programs and loops | at least 57 | 57 | 57 | — |
| record | SIMD instructions that Blood does not hold up | at least 50 | 40 | 40 | — |
| **must** | SIMD: run time vs Wasmer (mean) | below 1 | 0.26 | 0.26 | ✅ |
| **must** | SIMD: run time vs Wasmer (worst) | at most 1.02 | 1.00 | 1.00 | ✅ |
| **must** | SIMD: run time vs Wasmtime (mean) | below 1 | 0.64 | 0.64 | ✅ |
| **must** | SIMD: run time vs Wasmtime (worst) | at most 1.02 | 0.98 | 0.98 | ✅ |
| **must** | SIMD: run time vs wasm2go (worst) | below 1 | 0.04 | 0.04 | ✅ |
| **must** | SIMD: run time vs wasm2go default (worst) | below 1 | 0.30 | 0.30 | ✅ |
| **must** | SIMD: peak memory vs wasm2go (worst) | below 1 | 0.50 | 0.50 | ✅ |
| **must** | SIMD: peak memory vs wasm2go default (worst) | below 1 | 0.48 | 0.47 | ✅ |
| **must** | SIMD instructions vs Wasmer (mean) | below 1 | 0.41 | 0.41 | ✅ |
| **must** | SIMD instructions vs Wasmtime (mean) | below 1 | 0.94 | 0.94 | ✅ |
| **must** | SIMD instructions slower than in Wasmer or Wasmtime | at most 0 | 0 | 0 | ✅ |
| goal | SIMD: run time vs WAVM (mean) | at most 1 | 0.78 | 0.78 | ✅ |
| goal | SIMD instructions vs WAVM (mean) | at most 1 | 0.75 | 0.75 | ✅ |
| goal | SIMD instructions vs wasm2go default (mean) | at most 1 | 0.49 | 0.49 | ✅ |
| record | SIMD: run time vs native (mean) | at most 1 | 0.98 | 0.99 | — |
| **must** | Exceptions: run time vs Wasmer (worst) | below 1 | 0.68 | 0.68 | ✅ |
| **must** | Exceptions: run time vs Wasmtime (worst) | below 1 | 0.59 | 0.59 | ✅ |
| record | Exceptions: run time vs native (mean) | at most 1 | 0.28 | 0.28 | — |
| **must** | Tail calls: run time vs Wasmer (worst) | below 1 | 0.89 | 0.90 | ✅ |
| **must** | Tail calls: run time vs Wasmtime (worst) | below 1 | 0.77 | 0.76 | ✅ |
| record | Tail calls: run time vs native (mean) | at most 1 | 1.10 | 1.10 | — |
| **must** | 64-bit memory: run time vs Wasmtime (worst) | below 1 | — | 0.90 | ✅ |
| record | 64-bit memory: run time vs native (mean) | at most 1 | — | 1.21 | — |
| goal | Default arena vs original malloc | at most 0.90 | 0.90 | 0.91 | ⚠️ not reached yet |
| goal | --fast vs default | at most 0.95 | 0.97 | 0.97 | ⚠️ not reached yet |
| goal | Heap size vs original malloc (worst) | at most 1.50 | 1.45 | 1.45 | ✅ |
| goal | Physical memory per instance (KB) | at most 64 | 3.26 | 3.26 | ✅ |
| goal | Functions translated (%) | at least 100 | 100 | 100 | ✅ |
| goal | Source growth (worst, factor) | at most 8 | 5.49 | 5.49 | ✅ |
| goal | Allocations in the translator (per function) | at most 0.50 | 0.25 | 0.26 | ✅ |
| **must** | Official spec tests failed | at most 0 | 0 | 0 | ✅ |
| record | Official spec tests covered (%) | at least 100 | 97.23 | 97.49 | — |
| **must** | Differences from wasmtime in fuzzing | at most 0 | 0 | 0 | ✅ |
| **must** | Out-of-bounds accesses that trap with `--strict` (%) | at least 100 | 100 | 100 | ✅ |
| record | Run time with `--strict` vs default | at most 1 | 1.57 | 1.58 | — |

## Details

**Compared with wasm2go -pure** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 82.8 / 144.8 / **0.57** | 4.1 / 9.4 / **0.44** | 1051.8 / 1505.1 / **0.70** |
| run md5 | 48.6 / 60.9 / **0.80** | 4.1 / 9.6 / **0.43** | 336.2 / 349.6 / **0.96** |
| run crc32 | 13.9 / 21.4 / **0.65** | 4.0 / 9.6 / **0.42** | 142.6 / 285.5 / **0.50** |
| run blake3 | 46.8 / 56.7 / **0.83** | 4.0 / 9.9 / **0.41** | 533.6 / 639.0 / **0.84** |
| run zstd | 34.3 / 54.9 / **0.62** | 53.6 / 59.8 / **0.90** | 384.6 / 733.2 / **0.52** |
| run json | 85.5 / 121.6 / **0.70** | 42.4 / 54.0 / **0.79** | 956.9 / 1528.4 / **0.63** |
| run json_small | 90.7 / 147.0 / **0.62** | 4.2 / 9.5 / **0.44** | 1169.8 / 2020.2 / **0.58** |
| run sqlite | 94.2 / 127.2 / **0.74** | 7.6 / 13.9 / **0.54** | 991.0 / 1445.0 / **0.69** |
| run matmul | 6.1 / 254.3 / **0.02** | 5.7 / 11.4 / **0.50** | 89.9 / 2216.1 / **0.04** |
| run dot8 | 3.7 / 168.6 / **0.02** | 5.1 / 11.5 / **0.44** | 47.0 / 925.3 / **0.05** |
| run mandelbrot | 7.6 / 197.2 / **0.04** | 5.4 / 11.2 / **0.48** | 44.8 / 769.5 / **0.06** |
| run chacha20 | 7.7 / 398.6 / **0.02** | 5.6 / 11.4 / **0.49** | 46.3 / 1143.7 / **0.04** |
| run lines | 6.9 / 253.4 / **0.03** | 5.5 / 11.4 / **0.49** | 85.1 / 1171.2 / **0.07** |
| run blend | 25.6 / 1362.0 / **0.02** | 5.6 / 11.3 / **0.50** | 173.7 / 3454.2 / **0.05** |
| run mesh | 13.9 / 391.5 / **0.04** | 5.6 / 11.5 / **0.49** | 123.7 / 2063.0 / **0.06** |
| translate zstd | 3.9 / 406.0 / **0.01** | 3.9 / 36.8 / **0.11** | 17.5 / 4249.5 / **0.00** |
| translate cjson | 3.3 / 559.1 / **0.01** | 3.6 / 51.4 / **0.07** | 13.6 / 6094.0 / **0.00** |
| translate sqlite | 12.2 / 6185.5 / **0.00** | 8.8 / 403.0 / **0.02** | 236.3 / 69354.6 / **0.00** |
| translate + build zstd | 3156.7 / 1413.7 / **2.23** | 286.0 / 151.9 / **1.88** | — |

**Compared with wasm2go default** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 82.8 / 145.2 / **0.57** | 4.1 / 10.3 / **0.40** | 1051.8 / 1507.7 / **0.70** |
| run md5 | 48.6 / 60.9 / **0.80** | 4.1 / 10.4 / **0.39** | 336.2 / 349.6 / **0.96** |
| run crc32 | 13.9 / 21.4 / **0.65** | 4.0 / 10.3 / **0.39** | 142.6 / 285.6 / **0.50** |
| run blake3 | 46.8 / 57.6 / **0.81** | 4.0 / 10.2 / **0.40** | 533.6 / 646.7 / **0.83** |
| run zstd | 34.3 / 56.1 / **0.61** | 53.6 / 60.8 / **0.88** | 384.6 / 740.5 / **0.52** |
| run json | 85.5 / 139.0 / **0.61** | 42.4 / 54.5 / **0.78** | 956.9 / 1633.6 / **0.59** |
| run json_small | 90.7 / 164.6 / **0.55** | 4.2 / 10.3 / **0.40** | 1169.8 / 2137.8 / **0.55** |
| run sqlite | 94.2 / 143.7 / **0.66** | 7.6 / 13.6 / **0.55** | 991.0 / 1538.9 / **0.64** |
| run matmul | 6.1 / 20.6 / **0.30** | 5.7 / 12.0 / **0.47** | 89.9 / 369.6 / **0.24** |
| run dot8 | 3.7 / 16.7 / **0.22** | 5.1 / 11.9 / **0.43** | 47.0 / 192.8 / **0.24** |
| run mandelbrot | 7.6 / 31.9 / **0.24** | 5.4 / 11.7 / **0.46** | 44.8 / 310.0 / **0.14** |
| run chacha20 | 7.7 / 43.7 / **0.18** | 5.6 / 12.0 / **0.47** | 46.3 / 368.5 / **0.13** |
| run lines | 6.9 / 38.1 / **0.18** | 5.5 / 11.8 / **0.47** | 85.1 / 429.7 / **0.20** |
| run blend | 25.6 / 100.2 / **0.26** | 5.6 / 12.0 / **0.47** | 173.7 / 711.1 / **0.24** |
| run mesh | 13.9 / 75.4 / **0.18** | 5.6 / 11.9 / **0.47** | 123.7 / 843.7 / **0.15** |
| translate zstd | 3.9 / 2849.6 / **0.00** | 3.9 / 153.5 / **0.03** | 17.5 / 31033.0 / **0.00** |
| translate cjson | 3.3 / 8068.0 / **0.00** | 3.6 / 396.6 / **0.01** | 13.6 / 98242.3 / **0.00** |
| translate sqlite | 12.2 / 44619.1 / **0.00** | 8.8 / 1524.9 / **0.01** | 236.3 / 568210.7 / **0.00** |
| translate + build zstd | 3156.7 / 3493.3 / **0.90** | 286.0 / 156.9 / **1.82** | — |

| Run | Time, ms (blood / WAVM / Wasmer / Wasmtime / native) | Million instructions (blood / WAVM / Wasmer / Wasmtime / native) | Peak, MB (blood / WAVM / Wasmer / Wasmtime / native) |
|---|---|---|---|
| sha256 | 82.8 / 97.1 / 86.4 / 137.4 / 84.2 | 1051.8 / 1044.1 / 1081.6 / 1432.2 / 1007.7 | 4.1 / 45.6 / 17.8 / 16.9 / 1.3 |
| md5 | 48.6 / 48.7 / 68.2 / 61.3 / 48.5 | 336.2 / 335.8 / 340.8 / 349.1 / 319.9 | 4.1 / 45.5 / 17.8 / 16.9 / 1.3 |
| crc32 | 13.9 / 14.3 / 16.1 / 16.7 / 14.9 | 142.6 / 156.5 / 202.8 / 278.2 / 151.0 | 4.0 / 45.5 / 17.8 / 16.9 / 1.3 |
| blake3 | 46.8 / 48.6 / 47.6 / 49.7 / 45.4 | 533.6 / 551.3 / 535.4 / 578.8 / 522.0 | 4.0 / 45.5 / 17.8 / 17.0 / 1.3 |
| zstd | 34.3 / 38.0 / 44.2 / 44.8 / 24.1 | 384.6 / 419.2 / 524.6 / 538.1 / 245.0 | 53.6 / 93.5 / 61.1 / 60.2 / 43.1 |
| json | 85.5 / 98.1 / 97.6 / 120.6 / 108.7 | 956.9 / 1123.2 / 1143.0 / 1414.8 / 1030.8 | 42.4 / 90.2 / 61.6 / 60.7 / 51.6 |
| json_small | 90.7 / 121.6 / 132.4 / 146.5 / 89.1 | 1169.8 / 1583.7 / 1699.6 / 1901.9 / 1216.7 | 4.2 / 46.4 / 18.5 / 17.0 / 1.4 |
| sqlite | 94.2 / 97.9 / 103.0 / 126.8 / — | 991.0 / 1037.0 / 1094.6 / 1266.5 / — | 7.6 / 80.9 / 33.0 / 22.5 / — |
| matmul | 6.1 / 6.1 / 6.1 / 6.9 / 5.8 | 89.9 / 96.7 / 89.9 / 122.1 / 76.9 | 5.7 / 47.3 / 19.6 / 18.4 / 4.9 |
| dot8 | 3.7 / 10.6 / 30.0 / 9.7 / 5.7 | 47.0 / 80.9 / 106.3 / 93.7 / 49.9 | 5.1 / 47.3 / 19.6 / 18.6 / 4.9 |
| mandelbrot | 7.6 / 9.6 / 16.5 / 9.3 / 7.5 | 44.8 / 57.9 / 73.6 / 47.7 / 42.2 | 5.4 / 47.0 / 19.4 / 18.3 / 4.8 |
| chacha20 | 7.7 / 7.3 / 14.5 / 11.2 / 9.8 | 46.3 / 39.8 / 90.6 / 69.3 / 46.5 | 5.6 / 47.2 / 19.6 / 18.4 / 4.9 |
| lines | 6.9 / 8.7 / 212.4 / 16.4 / 8.7 | 85.1 / 93.7 / 1473.6 / 145.2 / 93.1 | 5.5 / 47.1 / 19.5 / 18.4 / 4.9 |
| blend | 25.6 / 32.9 / 53.0 / 44.2 / 17.5 | 173.7 / 222.8 / 291.6 / 324.4 / 114.7 | 5.6 / 47.3 / 19.6 / 18.5 / 4.9 |
| mesh | 13.9 / 14.0 / 75.3 / 14.2 / 9.9 | 123.7 / 145.6 / 637.0 / 131.0 / 101.1 | 5.6 / 47.1 / 19.6 / 18.6 / 4.9 |
| parser | 10.7 / — / 15.8 / 18.3 / 8.8 | 111.9 / — / 167.9 / 171.0 / 87.8 | 4.5 / — / 19.7 / 17.5 / 3.9 |
| parser_errors | 5.9 / — / 356.1 / 32.1 / 91.6 | 62.1 / — / 4412.4 / 339.1 / 1211.6 | 4.5 / — / 85.3 / 17.7 / 4.0 |
| interpreter | 26.9 / — / 30.1 / 91.0 / 22.8 | 250.2 / — / 368.6 / 553.5 / 132.0 | 4.2 / — / 18.0 / 17.2 / 1.5 |
| lexer | 28.9 / — / 32.8 / 37.9 / 28.3 | 143.9 / — / 169.4 / 243.0 / 140.9 | 4.0 / — / 17.9 / 17.0 / 1.4 |
| tree | 68.0 / — / — / 75.8 / 63.5 | 85.4 / — / — / 131.6 / 52.5 | 11.3 / — / — / 18.5 / 8.6 |
| routes | 17.5 / — / — / 20.7 / 12.9 | 72.8 / — / — / 114.4 / 34.4 | 9.5 / — / — / 22.3 / 6.7 |

**SIMD instructions**: time of one step, and its ratio to others, below 1 is faster

| Loop | blood, ns | Wasmer | Wasmtime | WAVM | wasm2go default | wasm2go -pure |
|---|---:|---:|---:|---:|---:|---:|
| bitwise | 2.33 | 0.02 | 0.80 | **1.33** | 0.32 | 0.04 |
| add_int | 4.68 | 0.66 | 1.00 | 1.00 | 0.63 | 0.07 |
| mul_small | 3.18 | 0.60 | 1.00 | 1.00 | 0.71 | 0.09 |
| mul_i64 | 0.90 | 1.00 | 0.17 | 0.39 | 0.04 | 0.03 |
| saturate | 5.28 | 0.67 | 1.00 | 1.00 | 0.67 | 0.08 |
| abs_neg | 8.80 | 0.33 | 1.00 | 1.00 | 0.77 | 0.08 |
| popcnt | 1.74 | 0.45 | 0.99 | 0.99 | 0.56 | 0.06 |
| avgr | 1.16 | 0.47 | 1.00 | 1.00 | 0.46 | 0.06 |
| minmax_int | 8.80 | 0.55 | 1.00 | 1.00 | 0.76 | 0.07 |
| shift | 14.92 | 0.31 | 0.95 | 1.01 | 0.39 | 0.07 |
| shift_fixed | 6.45 | 0.46 | 1.00 | **1.38** | 0.33 | 0.06 |
| compare_small | 22.60 | 0.36 | 1.01 | 0.70 | 0.91 | 0.09 |
| compare_large | 17.28 | 0.35 | 0.98 | 0.68 | 0.84 | 0.08 |
| compare_float | 3.24 | 0.41 | 0.46 | 0.24 | 0.33 | 0.03 |
| masks | 5.92 | 0.90 | 1.02 | 0.53 | 0.37 | 0.07 |
| shuffle | 0.59 | 0.14 | 0.19 | **1.09** | 0.07 | 0.01 |
| swizzle | 2.33 | 0.06 | 1.00 | 1.00 | 0.38 | 0.06 |
| extend | 2.57 | 0.53 | 0.69 | 1.00 | 0.50 | 0.02 |
| narrow | 2.65 | 0.42 | 1.00 | **1.13** | 0.50 | 0.05 |
| extmul_small | 2.69 | 0.40 | 0.95 | 0.80 | 0.52 | 0.03 |
| extmul_large | 1.37 | 0.22 | 0.53 | 0.41 | 0.28 | 0.03 |
| pairwise | 2.82 | 0.96 | **2.14** | **1.20** | **1.13** | 0.05 |
| dot | 4.64 | 0.81 | **1.22** | 0.99 | 0.94 | 0.09 |
| q15mulr | 3.96 | 0.61 | **1.96** | 0.60 | 0.93 | 0.18 |
| arith_f32 | 3.88 | 1.00 | 0.98 | 0.99 | 0.97 | 0.05 |
| arith_f64 | 7.07 | 1.00 | 0.99 | 0.99 | 1.00 | 0.09 |
| muladd_f32 | 2.10 | 0.64 | 1.00 | 1.00 | 0.59 | 0.05 |
| minmax_f32 | 3.09 | 0.31 | **3.09** | 0.12 | **1.87** | 0.08 |
| minmax_f64 | 3.09 | 0.60 | **3.09** | 0.23 | **1.88** | 0.08 |
| pminmax | 1.92 | 0.75 | **1.08** | 0.21 | 0.42 | 0.04 |
| round | 2.94 | 0.91 | 1.00 | 1.00 | 0.76 | 0.04 |
| nearest | 2.36 | **1.99** | **2.24** | **2.14** | 1.04 | 0.06 |
| to_float | 3.24 | 0.80 | 0.90 | 0.92 | 0.52 | 0.05 |
| to_int | 2.64 | 0.28 | 0.98 | 0.13 | 0.52 | 0.06 |
| load_wide | 2.36 | 0.53 | 0.62 | **1.33** | 0.20 | 0.02 |
| load_one | 3.56 | 0.45 | 0.50 | 0.96 | 0.17 | 0.02 |
| store_lane | 4.74 | 0.64 | 0.84 | 0.97 | 0.41 | 0.12 |
| splat | 3.23 | 0.73 | 1.00 | 0.79 | 0.42 | 0.06 |
| lanes_int | 5.22 | 1.00 | 0.70 | 0.84 | 0.33 | 0.03 |
| lanes_float | 1.36 | 0.53 | 0.77 | 0.84 | 0.14 | 0.01 |
| relaxed_madd_f32 | 1.83 | 0.55 | 0.94 | — | — | — |
| relaxed_madd_f64 | 1.82 | 0.55 | 0.94 | — | — | — |
| relaxed_minmax_f32 | 1.27 | 0.13 | **1.27** | — | — | — |
| relaxed_minmax_f64 | 1.27 | 0.25 | **1.27** | — | — | — |
| relaxed_select | 5.28 | 0.02 | 1.00 | — | — | — |
| relaxed_swizzle | 0.68 | 0.04 | 0.72 | — | — | — |
| relaxed_to_int | 2.94 | 0.35 | 1.02 | — | — | — |
| relaxed_q15mulr | 3.54 | 0.54 | **1.75** | — | — | — |
| relaxed_dot | 0.88 | 0.71 | 0.88 | — | — | — |
| relaxed_dot_add | 0.52 | 0.21 | 0.63 | — | — | — |

**Allowed to be slower**, because Blood itself, not the translation, holds them up (ratio to Wasmer / Wasmtime):

- minmax_f32 (0.31 / 3.09): Blood has no minimum and maximum of lanes in which NaN wins, `fmin` and `fmax` on ARM, so they take comparisons and selections
- minmax_f64 (0.60 / 3.09): the same with lanes of 64 bits
- nearest (1.99 / 2.24): Blood has no rounding to the nearest even number, `frintn` on ARM, so it takes two additions and a selection
- pairwise (0.96 / 2.14): Blood has no addition of neighbouring lanes, `saddlp` and `uaddlp` on ARM, so it takes shifts and an addition
- dot (0.81 / 1.22): Blood has no addition of neighbouring lanes, `addp` on ARM, and LLVM only finds it if another instruction hides the products
- q15mulr (0.61 / 1.96): Blood has no rounded and saturated product of lanes, `sqrdmulh` on ARM, so it takes products of twice the width
- pminmax (0.75 / 1.08): Blood leaves the order of instructions to LLVM, whose choice costs one more copy of a register in each round
- relaxed_minmax_f32 (0.13 / 1.27): for the same reason as minmax_f32
- relaxed_minmax_f64 (0.25 / 1.27): for the same reason as minmax_f32
- relaxed_q15mulr (0.54 / 1.75): for the same reason as q15mulr

**The converter**, by number of threads (time, ms / peak, MB / million instructions)

| Module | 1 | 2 | 4 |
|---|---|---|---|
| sqlite | 30.3 / 5.9 / 234.8 | 17.3 / 7.2 / 235.7 | 12.5 / 9.1 / 236.3 |
| esbuild | 439.2 / 38.0 / 4318.7 | 232.7 / 44.0 / 4321.1 | 143.9 / 51.4 / 4323.3 |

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
| `alloc.default` | Default arena vs original malloc | Time ratio for cJSON (geometric mean of one 6 MB document and 20,000 documents of 1 KB) |
| `alloc.fast` | --fast vs default | As above. Close to 1, --fast is not worth its risks |
| `heap.worst` | Heap size vs original malloc (worst) | Ratio of the largest number of linear memory pages in four patterns: random, with long-lived blocks, changing sizes, JSON |
| `instance.kb` | Physical memory per instance (KB) | Growth of the RSS per instance from 1024 to 3072 zstd instances |
| `convert.covered` | Functions translated (%) | Of all functions in esbuild 0.28.2 |
| `convert.growth` | Source growth (worst, factor) | Generated code ÷ Wasm, for zstd, cJSON, SQLite and esbuild |
| `convert.allocations` | Allocations in the translator (per function) | Heap allocations while translating esbuild on one thread ÷ number of functions |
| `spec` | Official spec tests failed | Assertions of the official WebAssembly 2.0 tests with an unexpected result, in total for `--strict`, no options, `--restructure` and `--state-machines`. Does not count where the default differs from the specification on purpose (out-of-bounds accesses and the bits of a NaN) |
| `spec.coverage` | Official spec tests covered (%) | Share of all assertions that ran and passed (`--strict`). The others need unsupported features, link modules or test the text format |
| `fuzz` | Differences from wasmtime in fuzzing | Calls the functions of 240 random modules, a third of them from wasm-smith, and counts differences from wasmtime in results, traps and the whole memory. Total for the same four modes as the spec tests. The modules change with every commit |
| `strict` | Out-of-bounds accesses that trap with `--strict` (%) | Share of the out-of-bounds memory accesses in the official spec tests that trapped |
| `strict.time` | Run time with `--strict` vs default | Time ratio for zstd and cJSON with a 6 MB document (geometric mean) |
