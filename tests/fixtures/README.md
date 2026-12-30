# Test data

| File | Source | License |
|---|---|---|
| `hash_*.wasm` | npm `hash-wasm` 4.13.0 | `LICENSE.hash-wasm` |
| `zstd.wasm` | npm `zstddec` 0.3.4 | `LICENSE.zstddec` |
| `cjson.wasm` | `src/cJSON.c` (1.7.18) and `src/cjson_app.c` | `LICENSE.cJSON` |
| `heap_stress.wasm` | `src/heap_stress.c` | this repository |
| `aligned_stress.wasm` | `src/aligned_stress.c` | this repository |
| `simd.wasm` | `src/simd.c`, `src/meshoptimizer/vertexcodec.cpp` (1.3, unmodified) | this repository; `src/meshoptimizer/LICENSE.md` |
| `simd_ops.wasm` | `src/simd_ops.c` | this repository |
| `relaxed_ops.wasm` | `src/relaxed_ops.c` | this repository |
| `errors.wasm`, `errors_old.wasm` | `src/errors.cpp`, with the C++ libraries of wasi-sdk 35 and Zig 0.15.2 | this repository; the libraries: Apache-2.0 with the LLVM exception |
| `tails.wasm` | `src/tails.c` | this repository |
| `wide.wasm` | `src/wide.c` | this repository |
| `objects.wasm` | `src/objects.wat`, written by hand. `src/objects.c` has the same programs, to measure native speed | this repository |
| `simplelib.wasm` | wasmify, `testdata/simplelib_proto`, commit 7578e43 | `LICENSE.wasmify` |
| `simplelib.request` | what protoc 29.3 sends to a plugin for `simplelib.proto` from there | `LICENSE.wasmify` |
| `wasi.wat`, `files.wat`, `callbacks.wat` | written by hand | this repository |
| `words.zst`, `records.json` | generated from random numbers | this repository |

Our own modules were built with wasi-sdk 35.

```sh
clang --target=wasm32-wasip1 -O3 -mexec-model=reactor -Wl,--strip-debug -o cjson.wasm src/cjson_app.c src/cJSON.c
clang --target=wasm32-wasip1 -O3 -mexec-model=reactor -Wl,--strip-debug -o heap_stress.wasm src/heap_stress.c
clang --target=wasm32-wasip1 -O3 -mexec-model=reactor -Wl,--strip-debug -o aligned_stress.wasm src/aligned_stress.c
```

The modules with SIMD were built with Zig 0.15.2 by `build-simd.sh`, those with exceptions by `build-errors.sh`, the one with tail calls by `build-tails.sh`, and the one with a 64-bit memory by `build-wide.sh`. `objects.wasm` is what `wasm-tools parse` makes of its source. `errors.wasm` has the instructions of WebAssembly 3.0, `errors_old.wasm` the older ones.

`src/hash-wasm/` holds the unmodified C sources (4.13.0) behind `hash_*.wasm`. They are used to measure native speed.

The expected results come from other implementations: Python's `hashlib` and `zlib` and Node.js (V8) for the hashes, the `zstd` command for zstd, and native builds of the same source for cJSON, `errors.cpp`, `tails.c`, `wide.c` and `objects.c`.
