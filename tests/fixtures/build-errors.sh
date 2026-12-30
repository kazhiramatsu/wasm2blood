#!/bin/sh
# Makes the two modules with C++ exceptions, each with the instructions of one version of WebAssembly's exceptions.
# SDK is the directory of wasi-sdk 35, whose libraries have the newer ones. For the older ones, which many compilers still write, Zig 0.15.2
# brings the sources of the files that throw and catch.
set -eu
cd "$(dirname "$0")/src"
"$SDK/bin/clang++" --target=wasm32-wasip1 -O3 -std=c++17 -Wall -fwasm-exceptions -mllvm -wasm-use-legacy-eh=false -mexec-model=reactor \
  -Wl,--strip-debug -lunwind -o ../errors.wasm errors.cpp

lib=$(zig env | sed -n 's/^ *\.lib_dir = "\(.*\)",$/\1/p')
out=$(mktemp -d)
flags="-target wasm32-wasi -mcpu=generic+bulk_memory+exception_handling -O3 -DNDEBUG -fwasm-exceptions -mllvm -wasm-use-legacy-eh=true"
for file in cxa_exception cxa_personality; do
  zig c++ $flags -std=c++23 -w -D_LIBCPP_BUILDING_LIBRARY -D_LIBCXXABI_BUILDING_LIBRARY -D_LIBCXXABI_HAS_NO_THREADS \
    -DLIBCXX_BUILDING_LIBCXXABI -I"$lib/libcxxabi/include" -I"$lib/libcxxabi/src" -I"$lib/libunwind/include" -I"$lib/libcxx/src" \
    -I"$lib/libcxx/include" -c "$lib/libcxxabi/src/$file.cpp" -o "$out/$file.o"
done
zig cc $flags -w -D_LIBUNWIND_HAS_NO_THREADS -D_LIBUNWIND_HIDE_SYMBOLS -fdeclspec -I"$lib/libunwind/include" \
  -c "$lib/libunwind/src/Unwind-wasm.c" -o "$out/unwind.o"
zig c++ $flags -std=c++17 -Wall -c errors.cpp -o "$out/errors.o"
zig c++ $flags -mexec-model=reactor -Wl,--strip-debug -Wl,-z,stack-size=65536 -o ../errors_old.wasm \
  "$out/errors.o" "$out/cxa_exception.o" "$out/cxa_personality.o" "$out/unwind.o"
chmod 644 ../errors.wasm ../errors_old.wasm
rm "$out/errors.o" "$out/cxa_exception.o" "$out/cxa_personality.o" "$out/unwind.o"
rmdir "$out"
