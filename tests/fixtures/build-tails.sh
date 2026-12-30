#!/bin/sh
# Makes the module with tail calls with Zig 0.15.2, which brings clang and a C library for WebAssembly.
set -eu
cd "$(dirname "$0")/src"
zig cc -target wasm32-wasi -mcpu=generic+tail_call+bulk_memory -O3 -DNDEBUG -Wall -mexec-model=reactor -Wl,--strip-debug -Wl,-z,stack-size=65536 \
  -o ../tails.wasm tails.c
chmod 644 ../tails.wasm
