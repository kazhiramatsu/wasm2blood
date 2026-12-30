#!/bin/sh
# Makes the SIMD modules with Zig 0.15.2, which brings clang and a C library for WebAssembly.
set -eu
cd "$(dirname "$0")/src"
flags="-target wasm32-wasi -mcpu=generic+simd128+bulk_memory -O3 -DNDEBUG -Wall"
out=$(mktemp -d)
# Loops of one kind of instruction each, so the compiler may not use others.
for module in simd_ops relaxed_ops; do
  zig cc -target wasm32-freestanding -mcpu=generic+simd128+relaxed_simd -O3 -fno-vectorize -fno-slp-vectorize -ffp-contract=off -nostdlib -Wall \
    -Wl,--no-entry -Wl,--strip-debug -o ../$module.wasm $module.c
done
zig cc $flags -c simd.c -o "$out/simd.o"
zig c++ $flags -fno-exceptions -fno-rtti -c meshoptimizer/vertexcodec.cpp -o "$out/vertexcodec.o"
zig cc -target wasm32-wasi -O3 -mexec-model=reactor -Wl,--strip-debug -Wl,-z,stack-size=65536 -o ../simd.wasm "$out/simd.o" "$out/vertexcodec.o"
rm "$out/simd.o" "$out/vertexcodec.o"
rmdir "$out"
