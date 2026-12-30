#!/bin/sh
# Makes the modules with C++ exceptions with Zig 0.15.2, whose own C++ library for WebAssembly is built without them. So this compiles
# the two files that throw and catch, and the one that they need from libunwind, once more.
set -eu
cd "$(dirname "$0")/src"
lib=$(zig env | sed -n 's/^ *\.lib_dir = "\(.*\)",$/\1/p')
out=$(mktemp -d)
for form in errors:false errors_old:true; do
  flags="-target wasm32-wasi -mcpu=generic+bulk_memory+exception_handling -O3 -DNDEBUG -fwasm-exceptions -mllvm -wasm-use-legacy-eh=${form#*:}"
  for file in cxa_exception cxa_personality; do
    zig c++ $flags -std=c++23 -w -D_LIBCPP_BUILDING_LIBRARY -D_LIBCXXABI_BUILDING_LIBRARY -D_LIBCXXABI_HAS_NO_THREADS \
      -DLIBCXX_BUILDING_LIBCXXABI -I"$lib/libcxxabi/include" -I"$lib/libcxxabi/src" -I"$lib/libunwind/include" -I"$lib/libcxx/src" \
      -I"$lib/libcxx/include" -c "$lib/libcxxabi/src/$file.cpp" -o "$out/$file.o"
  done
  zig cc $flags -w -D_LIBUNWIND_HAS_NO_THREADS -D_LIBUNWIND_HIDE_SYMBOLS -fdeclspec -I"$lib/libunwind/include" \
    -c "$lib/libunwind/src/Unwind-wasm.c" -o "$out/unwind.o"
  zig c++ $flags -std=c++17 -Wall -c errors.cpp -o "$out/errors.o"
  zig c++ $flags -mexec-model=reactor -Wl,--strip-debug -Wl,-z,stack-size=65536 -Wl,--export=malloc -Wl,--export=free \
    -o "../${form%:*}.wasm" "$out/errors.o" "$out/cxa_exception.o" "$out/cxa_personality.o" "$out/unwind.o"
  chmod 644 "../${form%:*}.wasm"
done
rm "$out/errors.o" "$out/cxa_exception.o" "$out/cxa_personality.o" "$out/unwind.o"
rmdir "$out"
