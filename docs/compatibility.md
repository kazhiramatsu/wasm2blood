# Compatibility and limitations

[Back to wasm2blood](../README.md)

See the [feature table](../README.md#what-works) for support by extension and [WASI](usage.md#wasi) for host services.

## Known limits

- **Out-of-bounds accesses** within the [reserved address range](how-it-works.md#memory) can succeed beyond `memory.size` in default mode. Misaligned atomic accesses can also succeed. The specification requires both to trap. Use `--strict` for these checks. In our tests zstd and a large JSON document took about 1.7 times as long with this option.
- **Signaling NaNs** may survive arithmetic on scalars or vector lanes in default mode. Vector minimum and maximum can also return NaN bits outside the permitted set. `--strict` prevents both behaviors.
- **Floating-point comparisons on ARM** can give a wrong answer when LLVM turns `if x > C { x } else { C }` into `fmaxnm` and `x` is a signaling NaN or the operands are zeros of opposite signs. The converter rewrites comparisons with literal constants. When only LLVM sees the constant, for example after inlining, `--strict` protects scalar comparisons. In every mode, `pmin` and `pmax` select the bits of the first operand on ties and unordered comparisons. The converter also protects ordered SIMD comparisons when a [single lane of their mask selects a scalar](../tests/scripts/zeros.wast), including when a different lane contains infinity.
- **Sharing** across instances and packages applies to linear memories declared `shared` when using [`--shared` or `--shared-with`](threads.md). Tables and global variables belong to one instance even if imported. A stub in `imports.blood` can call another package.
- **Endless recursion** can run forever when Blood compiles tail calls into jumps or self-calls into loops. The specification leaves the maximum call depth to the implementation.
- **Large cycles of tail calls** exceeding 1,000 functions or 256 KiB of code cannot fit in one Blood function. The converter emits ordinary calls for these cycles, which can grow the stack.
- **Exception references** can keep objects alive, including references in the payload of a caught exception. The converter does not support `exnref` as a structure field or an array element.
- **Browser programs** need implementations of their JavaScript imports. The converter groups large sets of scalar globals by type and initializes them in batches. The [Dart](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52798349928/job/163429120988) and [Kotlin Compose](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52796549327/job/163423024102) examples from JetStream both built with generated stubs under a 13 GiB address space limit. These checks covered compilation only.
- **Large modules** can generate substantial source code. Translating esbuild (14 MB of Wasm) took just over 0.1 s and produced 82 MB of source. On an earlier version with 37 MB of source, `blood check` alone took about three and a half minutes and 10 GB of memory.
- **Linux memory reservations** of 4 GiB can fail when `vm.overcommit_memory` is 2, or when it is 0 and total RAM and swap are less than 4 GiB.

## Official test suite

The [official tests](https://github.com/WebAssembly/spec/tree/wg-3.0/test/core) for WebAssembly 3.0, together with those for [atomic instructions](https://github.com/WebAssembly/threads/blob/main/test/core/threads/atomic.wast) and [wide arithmetic](https://github.com/WebAssembly/wide-arithmetic/blob/main/test/core/wide-arithmetic.wast), contain 62,971 assertions. With `--strict`, wasm2blood runs [61,266 of them](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52917723132/job/163830181714) and passes them all. The others are out of scope because they

- test the text format, while wasm2blood only reads binaries (1,245),
- link several modules that share state or make several instances of one module (455), or
- expect a stack overflow where Blood needs no stack (5).

CI also runs the tests without `--strict`, to make sure that the default deviates from the specification only where the [known limits](#known-limits) describe it, and those for SIMD with `--x64`. In addition, it compares random modules with [Wasmtime](https://wasmtime.dev).

The [library tests](../harness/blood/library_tests.blood) run the first two consumers from `instance.wast` unchanged against a fresh host. The eight assertions check whether distinct and repeated imports of globals, tables, memories and exception tags refer to different objects or to the same one. Running the full script also requires linking the original provider instances. The eight checks are outside the count above.

Separately, [the twelve multithreaded scripts](https://github.com/WebAssembly/threads/tree/cc535ada1aa21cfaa3cabf3ac73b89acef78a0a0/test/core/threads) run with [`--shared` and `--shared-with`](threads.md). Each module becomes a separate Blood package. The [test harness](../harness/blood/threads_tests.blood) starts and joins the workers, checks 11 return assertions and handles four expected failures to resolve an import in a thread's local registry. These checks are outside the count above.

The [shared memory tests](../harness/blood/sharing_tests.blood) also replay 486 load and store assertions from 13 official SIMD scripts and our lane examples. The harness marks the memory in a copy of each binary as shared. It checks the same values and traps with ordinary control flow and again with `--restructure --state-machines --x64`.

Each mode also checks 552 results and traps from [memories](../tests/scripts/memories.wast) and [wide](../tests/scripts/wide.wast). The harness replays three self-contained modules with every nonempty combination of shared memories that have a declared maximum. These 13 layouts cover growth, copies between address widths and page counts that exceed 32 bits.
