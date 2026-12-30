#!/bin/sh
# Makes the module with a 64-bit memory with Zig 0.15.2, which brings clang. There is no C library for such modules.
set -eu
cd "$(dirname "$0")/src"
zig cc -target wasm64-freestanding -mcpu=generic+bulk_memory+sign_ext+nontrapping_fptoint -O3 -DNDEBUG -Wall -nostdlib -Wl,--no-entry -Wl,--strip-debug \
  -Wl,-z,stack-size=65536 -o ../wide.wasm wide.c
chmod 644 ../wide.wasm
