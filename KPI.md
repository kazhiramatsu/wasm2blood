# KPIs (8a06489)

| Kind | KPI | Limit | Before | Now | Verdict |
|---|---|---|---|---|---|
| record | Workloads | at least 8 | 8 | 8 | — |
| record | Processor of the host | at least 0 | 3401 | 3460 | — |
| **must** | Wrong results | at most 0 | 0 | 0 | ✅ |
| **must** | Run time vs wasm2go (worst) | below 1 | 0.83 | 0.83 | ✅ |
| **must** | Peak memory at run time vs wasm2go (worst) | below 1 | 0.90 | 0.90 | ✅ |
| **must** | Translation time vs wasm2go (worst) | below 1 | 0.01 | 0.01 | ✅ |
| **must** | Peak memory of translation vs wasm2go (worst) | below 1 | 0.10 | 0.10 | ✅ |
| record | Translate + build time vs wasm2go | below 1 | 2.14 | 2.05 | — |
| record | Peak memory of translate + build vs wasm2go | below 1 | 1.84 | 1.99 | — |
| **must** | Memory growth over repetitions | at most 0 | 0 | 0 | ✅ |
| goal | Run time vs wasm2go (mean) | at most 0.80 | 0.77 | 0.77 | ✅ |
| goal | Peak memory at run time vs wasm2go (mean) | at most 0.70 | 0.52 | 0.52 | ✅ |
| goal | Instructions vs wasm2go (worst) | at most 1 | 0.96 | 0.96 | ✅ |
| goal | Instructions vs wasm2go (mean) | at most 0.80 | 0.66 | 0.66 | ✅ |
| **must** | Run time vs wasm2go default (worst) | below 1 | 0.81 | 0.81 | ✅ |
| **must** | Peak memory at run time vs wasm2go default (worst) | below 1 | 0.88 | 0.88 | ✅ |
| **must** | Translation time vs wasm2go default (worst) | below 1 | 0.00 | 0.00 | ✅ |
| **must** | Peak memory of translation vs wasm2go default (worst) | below 1 | 0.02 | 0.02 | ✅ |
| record | Translate + build time vs wasm2go default | below 1 | 0.86 | 0.81 | — |
| record | Peak memory of translate + build vs wasm2go default | below 1 | 1.81 | 1.83 | — |
| goal | Run time vs wasm2go default (mean) | at most 0.80 | 0.72 | 0.71 | ✅ |
| goal | Instructions vs wasm2go default (mean) | at most 0.80 | 0.65 | 0.65 | ✅ |
| goal | Run time vs WAVM (mean) | at most 1 | 0.95 | 0.95 | ✅ |
| goal | Run time vs WAVM (worst) | at most 1 | 1.02 | 1.02 | ⚠️ not reached yet |
| goal | Instructions vs WAVM (mean) | at most 1 | 0.92 | 0.92 | ✅ |
| goal | Run time vs Wasmer (mean) | at most 0.90 | — | 0.87 | ✅ |
| goal | Run time vs Wasmer (worst) | at most 1 | — | 0.99 | ✅ |
| goal | Instructions vs Wasmer (mean) | at most 0.90 | 0.85 | 0.85 | ✅ |
| goal | Run time vs Wasmtime (mean) | at most 0.80 | — | 0.79 | ✅ |
| goal | Run time vs Wasmtime (worst) | at most 1 | — | 0.99 | ✅ |
| goal | Instructions vs Wasmtime (mean) | at most 0.80 | 0.73 | 0.73 | ✅ |
| record | Run time vs native (mean) | at most 1 | 1.02 | 1.03 | — |
| record | SIMD programs and loops | at least 57 | 47 | 57 | — |
| record | SIMD instructions that Blood does not hold up | at least 50 | 33 | 40 | — |
| **must** | SIMD: run time vs Wasmer (mean) | below 1 | — | 0.27 | ✅ |
| **must** | SIMD: run time vs Wasmer (worst) | at most 1.02 | — | 1.00 | ✅ |
| **must** | SIMD: run time vs Wasmtime (mean) | below 1 | — | 0.74 | ✅ |
| **must** | SIMD: run time vs Wasmtime (worst) | at most 1.02 | — | 0.98 | ✅ |
| **must** | SIMD: run time vs wasm2go (worst) | below 1 | — | 0.07 | ✅ |
| **must** | SIMD: run time vs wasm2go default (worst) | below 1 | — | 0.45 | ✅ |
| **must** | SIMD: peak memory vs wasm2go (worst) | below 1 | 0.48 | 0.50 | ✅ |
| **must** | SIMD: peak memory vs wasm2go default (worst) | below 1 | 0.47 | 0.48 | ✅ |
| **must** | SIMD instructions vs Wasmer (mean) | below 1 | — | 0.40 | ✅ |
| **must** | SIMD instructions vs Wasmtime (mean) | below 1 | — | 0.98 | ✅ |
| **must** | SIMD instructions slower than in Wasmer or Wasmtime | at most 0 | 0 | 3 | ❌ required, but missed |
| goal | SIMD: run time vs WAVM (mean) | at most 1 | — | 0.80 | ✅ |
| goal | SIMD instructions vs WAVM (mean) | at most 1 | — | 0.78 | ✅ |
| goal | SIMD instructions vs wasm2go default (mean) | at most 1 | — | 0.49 | ✅ |
| record | SIMD: run time vs native (mean) | at most 1 | — | 0.98 | — |
| goal | Default arena vs original malloc | at most 0.90 | 0.91 | 0.92 | ⚠️ not reached yet |
| goal | --fast vs default | at most 0.95 | 0.98 | 0.97 | ⚠️ not reached yet |
| goal | Heap size vs original malloc (worst) | at most 1.50 | 1.45 | 1.45 | ✅ |
| goal | Physical memory per instance (KB) | at most 64 | 3.30 | 3.28 | ✅ |
| goal | Functions translated (%) | at least 100 | 100 | 100 | ✅ |
| goal | Source growth (worst, factor) | at most 8 | 5.49 | 5.49 | ✅ |
| goal | Allocations in the translator (per function) | at most 0.50 | 0.29 | 0.25 | ✅ |
| **must** | Official spec tests failed | at most 0 | 0 | 0 | ✅ |
| record | Official spec tests covered (%) | at least 100 | 97.51 | 97.51 | — |
| **must** | Differences from wasmtime in fuzzing | at most 0 | 0 | 0 | ✅ |
| **must** | Out-of-bounds accesses that trap with `--strict` (%) | at least 100 | 100 | 100 | ✅ |
| record | Run time with `--strict` vs default | at most 1 | 1.57 | 1.35 | — |

## Details

**Compared with wasm2go -pure** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 71.7 / 112.1 / **0.64** | 4.0 / 9.4 / **0.43** | 1051.8 / 1505.1 / **0.70** |
| run md5 | 52.2 / 64.7 / **0.81** | 4.0 / 9.7 / **0.41** | 336.2 / 349.6 / **0.96** |
| run crc32 | 14.7 / 18.1 / **0.81** | 4.1 / 9.6 / **0.43** | 142.6 / 285.6 / **0.50** |
| run blake3 | 37.9 / 47.1 / **0.80** | 4.1 / 9.9 / **0.42** | 533.6 / 638.9 / **0.84** |
| run zstd | 27.8 / 35.1 / **0.79** | 53.6 / 59.8 / **0.90** | 384.6 / 733.1 / **0.52** |
| run json | 68.1 / 90.4 / **0.75** | 42.5 / 53.9 / **0.79** | 955.5 / 1528.4 / **0.63** |
| run json_small | 70.3 / 99.8 / **0.70** | 4.0 / 9.3 / **0.43** | 1169.8 / 2020.3 / **0.58** |
| run sqlite | 72.6 / 87.9 / **0.83** | 7.5 / 13.8 / **0.54** | 1009.9 / 1445.0 / **0.70** |
| run matmul | 6.4 / 202.2 / **0.03** | 5.6 / 11.3 / **0.50** | 89.9 / 2216.2 / **0.04** |
| run dot8 | 4.0 / 121.9 / **0.03** | 5.6 / 11.3 / **0.50** | 47.0 / 925.3 / **0.05** |
| run mandelbrot | 8.2 / 117.5 / **0.07** | 5.4 / 11.0 / **0.49** | 44.8 / 769.5 / **0.06** |
| run chacha20 | 7.2 / 305.5 / **0.02** | 5.7 / 11.3 / **0.50** | 46.3 / 1143.7 / **0.04** |
| run lines | 7.1 / 149.7 / **0.05** | 5.5 / 11.2 / **0.49** | 85.1 / 1171.1 / **0.07** |
| run blend | 27.1 / 831.1 / **0.03** | 5.5 / 11.5 / **0.48** | 173.7 / 3454.0 / **0.05** |
| run mesh | 13.4 / 244.3 / **0.05** | 5.7 / 11.5 / **0.50** | 123.7 / 2062.9 / **0.06** |
| translate zstd | 2.7 / 307.5 / **0.01** | 3.5 / 36.3 / **0.10** | 15.1 / 4310.3 / **0.00** |
| translate cjson | 2.4 / 430.2 / **0.01** | 3.3 / 52.5 / **0.06** | 11.6 / 6094.6 / **0.00** |
| translate sqlite | 8.3 / 4774.7 / **0.00** | 8.4 / 400.0 / **0.02** | 203.9 / 68439.2 / **0.00** |
| translate + build zstd | 1867.7 / 909.0 / **2.05** | 289.9 / 145.9 / **1.99** | — |

**Compared with wasm2go default** (blood / wasm2go / ratio)

| Step | Time, ms | Peak, MB | Million instructions |
|---|---|---|---|
| run sha256 | 71.7 / 113.0 / **0.63** | 4.0 / 10.4 / **0.39** | 1051.8 / 1507.7 / **0.70** |
| run md5 | 52.2 / 64.7 / **0.81** | 4.0 / 10.3 / **0.39** | 336.2 / 349.7 / **0.96** |
| run crc32 | 14.7 / 18.5 / **0.80** | 4.1 / 10.4 / **0.39** | 142.6 / 285.6 / **0.50** |
| run blake3 | 37.9 / 48.3 / **0.78** | 4.1 / 10.4 / **0.39** | 533.6 / 646.8 / **0.83** |
| run zstd | 27.8 / 35.8 / **0.78** | 53.6 / 60.8 / **0.88** | 384.6 / 740.5 / **0.52** |
| run json | 68.1 / 107.9 / **0.63** | 42.5 / 54.5 / **0.78** | 955.5 / 1633.6 / **0.58** |
| run json_small | 70.3 / 115.1 / **0.61** | 4.0 / 10.4 / **0.39** | 1169.8 / 2137.8 / **0.55** |
| run sqlite | 72.6 / 104.7 / **0.69** | 7.5 / 13.8 / **0.54** | 1009.9 / 1538.9 / **0.66** |
| run matmul | 6.4 / 14.1 / **0.45** | 5.6 / 12.0 / **0.47** | 89.9 / 369.5 / **0.24** |
| run dot8 | 4.0 / 18.3 / **0.22** | 5.6 / 12.1 / **0.46** | 47.0 / 192.9 / **0.24** |
| run mandelbrot | 8.2 / 35.6 / **0.23** | 5.4 / 11.7 / **0.46** | 44.8 / 310.1 / **0.14** |
| run chacha20 | 7.2 / 39.0 / **0.19** | 5.7 / 11.9 / **0.48** | 46.3 / 368.5 / **0.13** |
| run lines | 7.1 / 24.4 / **0.29** | 5.5 / 12.0 / **0.46** | 85.1 / 429.7 / **0.20** |
| run blend | 27.1 / 96.7 / **0.28** | 5.5 / 12.0 / **0.46** | 173.7 / 711.1 / **0.24** |
| run mesh | 13.4 / 68.3 / **0.20** | 5.7 / 11.9 / **0.48** | 123.7 / 843.7 / **0.15** |
| translate zstd | 2.7 / 2061.2 / **0.00** | 3.5 / 158.8 / **0.02** | 15.1 / 31491.5 / **0.00** |
| translate cjson | 2.4 / 6038.7 / **0.00** | 3.3 / 397.0 / **0.01** | 11.6 / 98527.0 / **0.00** |
| translate sqlite | 8.3 / 33165.6 / **0.00** | 8.4 / 1597.2 / **0.01** | 203.9 / 576156.3 / **0.00** |
| translate + build zstd | 1867.7 / 2308.1 / **0.81** | 289.9 / 158.3 / **1.83** | — |

| Run | Time, ms (blood / WAVM / Wasmer / Wasmtime / native) | Million instructions (blood / WAVM / Wasmer / Wasmtime / native) | Peak, MB (blood / WAVM / Wasmer / Wasmtime / native) |
|---|---|---|---|
| sha256 | 71.7 / 70.8 / 72.6 / 101.5 / 72.7 | 1051.8 / 1038.8 / 1081.5 / 1432.2 / 1007.7 | 4.0 / 45.7 / 17.7 / 16.9 / 1.3 |
| md5 | 52.2 / 52.2 / 72.2 / 64.7 / 51.7 | 336.2 / 336.4 / 340.8 / 349.1 / 319.9 | 4.0 / 45.6 / 17.8 / 17.0 / 1.3 |
| crc32 | 14.7 / 14.6 / 16.1 / 14.8 / 16.7 | 142.6 / 156.5 / 202.8 / 278.2 / 151.0 | 4.1 / 43.0 / 17.8 / 17.0 / 1.3 |
| blake3 | 37.9 / 37.1 / 38.3 / 41.3 / 37.6 | 533.6 / 550.1 / 535.4 / 578.8 / 522.0 | 4.1 / 45.8 / 17.8 / 17.0 / 1.3 |
| zstd | 27.8 / 29.6 / 30.9 / 31.5 / 18.0 | 384.6 / 417.2 / 524.6 / 538.1 / 245.0 | 53.6 / 93.8 / 61.1 / 60.3 / 43.2 |
| json | 68.1 / 78.5 / 77.9 / 94.4 / 82.4 | 955.5 / 1123.8 / 1143.0 / 1414.8 / 1030.8 | 42.5 / 90.3 / 61.8 / 60.6 / 51.6 |
| json_small | 70.3 / 93.2 / 99.8 / 108.5 / 62.8 | 1169.8 / 1583.8 / 1699.0 / 1901.9 / 1216.7 | 4.0 / 46.5 / 18.5 / 17.0 / 1.4 |
| sqlite | 72.6 / 70.9 / 75.8 / 100.4 / — | 1009.9 / 1039.4 / 1094.6 / 1266.5 / — | 7.5 / 80.9 / 33.0 / 22.5 / — |
| matmul | 6.4 / 6.4 / 6.4 / 6.6 / 5.4 | 89.9 / 96.8 / 89.9 / 122.1 / 76.9 | 5.6 / 47.4 / 19.6 / 18.6 / 4.9 |
| dot8 | 4.0 / 10.5 / 32.9 / 8.9 / 6.7 | 47.0 / 80.9 / 106.3 / 93.7 / 49.9 | 5.6 / 47.4 / 19.6 / 18.4 / 4.9 |
| mandelbrot | 8.2 / 10.5 / 18.0 / 9.6 / 8.5 | 44.8 / 57.9 / 73.6 / 47.7 / 42.2 | 5.4 / 47.2 / 19.4 / 18.3 / 4.8 |
| chacha20 | 7.2 / 6.2 / 14.1 / 9.9 / 8.7 | 46.3 / 39.7 / 90.6 / 69.3 / 46.5 | 5.7 / 47.4 / 19.6 / 18.6 / 4.9 |
| lines | 7.1 / 9.0 / 221.0 / 9.6 / 9.0 | 85.1 / 93.7 / 1473.6 / 145.2 / 93.1 | 5.5 / 47.3 / 19.5 / 18.3 / 4.9 |
| blend | 27.1 / 34.7 / 44.4 / 44.8 / 19.5 | 173.7 / 222.8 / 291.6 / 324.4 / 114.7 | 5.5 / 47.4 / 19.6 / 18.6 / 4.9 |
| mesh | 13.4 / 12.9 / 77.6 / 13.7 / 9.6 | 123.7 / 136.5 / 637.0 / 131.0 / 101.1 | 5.7 / 47.3 / 19.6 / 18.6 / 4.9 |

**SIMD instructions**: time of one step, and its ratio to others, below 1 is faster

| Loop | blood, ns | Wasmer | Wasmtime | WAVM | wasm2go default | wasm2go -pure |
|---|---:|---:|---:|---:|---:|---:|
| bitwise | 2.45 | 0.02 | 0.80 | **1.34** | 0.31 | 0.07 |
| add_int | 4.94 | 0.63 | 1.00 | 1.00 | 0.63 | 0.10 |
| mul_small | 3.34 | 0.57 | 1.00 | 1.00 | 0.68 | 0.16 |
| mul_i64 | 0.93 | 1.00 | 0.16 | 0.38 | 0.04 | 0.05 |
| saturate | 5.57 | 0.67 | 1.00 | 1.00 | 0.63 | 0.10 |
| abs_neg | 9.32 | 0.31 | 1.00 | 1.00 | 0.76 | 0.10 |
| popcnt | 1.83 | 0.42 | 1.00 | 1.00 | 0.53 | 0.09 |
| avgr | 1.20 | 0.46 | 0.99 | 1.00 | 0.42 | 0.07 |
| minmax_int | 9.32 | 0.54 | 1.00 | 1.00 | 0.77 | 0.10 |
| shift | 15.70 | 0.31 | 0.92 | 1.00 | 0.37 | 0.10 |
| shift_fixed | 7.12 | 0.46 | **1.14** | **1.65** | 0.34 | 0.10 |
| compare_small | 23.88 | 0.34 | 1.00 | 1.01 | 0.87 | 0.10 |
| compare_large | 18.17 | 0.33 | 0.97 | 0.94 | 0.82 | 0.10 |
| compare_float | 3.91 | 0.52 | 0.52 | 0.29 | 0.36 | 0.05 |
| masks | 5.73 | 0.80 | 0.92 | 0.51 | 0.42 | 0.13 |
| shuffle | 0.55 | 0.12 | 0.17 | **1.17** | 0.06 | 0.02 |
| swizzle | 2.45 | 0.06 | 1.00 | 1.00 | 0.37 | 0.09 |
| extend | 2.51 | 0.44 | 0.70 | 0.98 | 0.43 | 0.03 |
| narrow | 2.58 | 0.38 | 0.84 | **1.23** | 0.47 | 0.07 |
| extmul_small | 2.83 | 0.40 | 1.01 | 0.78 | 0.51 | 0.05 |
| extmul_large | 1.42 | 0.21 | 0.52 | 0.41 | 0.26 | 0.04 |
| pairwise | 2.91 | 0.92 | **2.33** | **1.18** | 1.01 | 0.09 |
| dot | 4.96 | 0.81 | **1.24** | 1.00 | 0.91 | 0.19 |
| q15mulr | 4.27 | 0.60 | **2.02** | 0.62 | 0.91 | 0.24 |
| arith_f32 | 2.50 | 1.00 | 1.00 | 1.00 | 0.97 | 0.05 |
| arith_f64 | 1.60 | 0.91 | 0.89 | 0.89 | 0.62 | 0.03 |
| muladd_f32 | 2.15 | 0.60 | 0.95 | 0.95 | 0.56 | 0.09 |
| minmax_f32 | 3.13 | 0.34 | **4.00** | 0.13 | **2.95** | 0.15 |
| minmax_f64 | 3.13 | 0.62 | **4.00** | 0.25 | **2.96** | 0.15 |
| pminmax | 2.03 | 0.76 | **1.08** | 0.22 | 0.46 | 0.07 |
| round | 3.26 | 0.91 | 0.95 | **1.16** | 0.80 | 0.08 |
| nearest | 2.58 | **2.06** | **2.36** | **2.24** | 0.99 | 0.12 |
| to_float | 3.29 | 0.75 | 0.81 | 0.96 | 0.47 | 0.07 |
| to_int | 2.80 | 0.28 | 1.00 | 0.12 | 0.49 | 0.08 |
| load_wide | 2.03 | 0.54 | 0.52 | **1.10** | 0.21 | 0.03 |
| load_one | 3.23 | 0.37 | 0.44 | 1.02 | 0.21 | 0.03 |
| store_lane | 5.36 | 0.64 | 0.88 | 0.94 | 0.42 | 0.14 |
| splat | 3.35 | 0.69 | 0.99 | 0.92 | 0.42 | 0.09 |
| lanes_int | 5.56 | 0.92 | 0.67 | 0.82 | 0.33 | 0.04 |
| lanes_float | 1.44 | 0.52 | 0.77 | 0.84 | 0.18 | 0.02 |
| relaxed_madd_f32 | 1.83 | 0.50 | 0.99 | — | — | — |
| relaxed_madd_f64 | 1.83 | 0.51 | 0.99 | — | — | — |
| relaxed_minmax_f32 | 1.33 | 0.14 | **1.70** | — | — | — |
| relaxed_minmax_f64 | 1.33 | 0.27 | **1.70** | — | — | — |
| relaxed_select | 5.57 | 0.02 | 1.00 | — | — | — |
| relaxed_swizzle | 0.63 | 0.04 | 0.82 | — | — | — |
| relaxed_to_int | 3.13 | 0.36 | **1.06** | — | — | — |
| relaxed_q15mulr | 3.70 | 0.52 | **1.75** | — | — | — |
| relaxed_dot | 0.94 | 0.69 | **1.20** | — | — | — |
| relaxed_dot_add | 0.51 | 0.19 | 1.05 | — | — | — |

**Allowed to be slower**, because Blood itself, not the translation, holds them up (ratio to Wasmer / Wasmtime):

- minmax_f32 (0.34 / 4.00): Blood has no minimum and maximum of lanes in which NaN wins, `fmin` and `fmax` on ARM, so they take comparisons and selections
- minmax_f64 (0.62 / 4.00): the same with lanes of 64 bits
- nearest (2.06 / 2.36): Blood has no rounding to the nearest even number, `frintn` on ARM, so it takes two additions and a selection
- pairwise (0.92 / 2.33): Blood has no addition of neighbouring lanes, `saddlp` and `uaddlp` on ARM, so it takes shifts and an addition
- dot (0.81 / 1.24): Blood has no addition of neighbouring lanes, `addp` on ARM, and LLVM only finds it if another instruction hides the products
- q15mulr (0.60 / 2.02): Blood has no rounded and saturated product of lanes, `sqrdmulh` on ARM, so it takes products of twice the width
- pminmax (0.76 / 1.08): Blood leaves the order of instructions to LLVM, whose choice costs one more copy of a register in each round
- relaxed_minmax_f32 (0.14 / 1.70): for the same reason as minmax_f32
- relaxed_minmax_f64 (0.27 / 1.70): for the same reason as minmax_f32
- relaxed_q15mulr (0.52 / 1.75): for the same reason as q15mulr

**The converter**, by number of threads (time, ms / peak, MB / million instructions)

| Module | 1 | 2 | 4 |
|---|---|---|---|
| sqlite | 21.0 / 5.5 / 202.4 | 12.0 / 6.9 / 203.3 | 8.5 / 8.3 / 203.9 |
| esbuild | 312.9 / 36.5 / 3909.7 | 168.3 / 42.2 / 3912.1 | 101.9 / 47.5 / 3913.9 |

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
