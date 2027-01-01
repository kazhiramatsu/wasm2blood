# How it works

[Back to wasm2blood](../README.md)

The translator lives in [converter](../converter/) and the embedded runtime in [runtime](../runtime/).

1. **Read and validate the module.** [`module.blood`](../converter/module.blood), [`validate.blood`](../converter/validate.blood) and [`calls.blood`](../converter/calls.blood) validate functions in parallel, collect call edges, discard unreachable functions and select small functions for inlining.
2. **Lower each function.** [`lower.blood`](../converter/lower.blood), [`objects.blood`](../converter/objects.blood), [`tails.blood`](../converter/tails.blood) and [`ir.blood`](../converter/ir.blood) produce 16-byte nodes with 32-bit IDs. Each worker resets its bump arena after each function.
3. **Rebuild [deeply nested control flow](#deep-nesting).** [`structure.blood`](../converter/structure.blood) limits the nesting depth of the resulting Blood code.
4. **Write source files.** [`emit.blood`](../converter/emit.blood) and [`output.blood`](../converter/output.blood) schedule one job per output file. Workers take the next job as soon as they are free. The result is independent of the number of workers.

Each thread has its own arena, list of calls and output buffer. The converter merges these lists at the end. We also tried sharing one arena and one list between all threads. For esbuild with four threads on Linux on ARM, that took 107 ms instead of 102 ms and 27% more instructions, but 37 MB of memory instead of 42 MB.

## Lowering expressions

The translator simulates the Wasm operand stack while reading a function. [`Lower.run`](../converter/lower.blood) keeps the most recent expression in an accumulator. A binary operation takes its right operand from the accumulator when available and pops the left operand from the rest of the stack. For example, in `(a + b) * (c + d)` the first sum waits on the stack while the accumulator holds the second sum. The generated Blood can use the whole expression directly.

Before control flow or an instruction that needs the full stack, the translator puts the pending operand back. A shared memory read goes into a temporary immediately so that a later write cannot change its value. Deep expressions also use temporaries to stay within Blood's parser limit.

In a [single-threaded comparison](https://github.com/kazhiramatsu/blood-tsrs/actions/runs/53130061214), the median time to translate the tsrs 7.1.0 Wasm fell from 207.6 to 199.1 ms on a Neoverse N2 and from 190.8 to 186.2 ms on a Xeon 6975P-C. Each converter ran 36 times in alternating order. Retired user instructions fell by 3.69% on ARM64. A separate Cachegrind run counted 4.04% fewer instructions on x64. The generated files matched byte for byte, so this saves translation time and leaves the TypeScript checker unchanged.

## Deep nesting

In Wasm, every case of a `switch` ends a block of its own, so a large `switch` is nested hundreds of blocks deep. Blood 0.0.28 accepts at most 93 nested `if`s. wasm2blood therefore rebuilds functions that nest too deeply from their control flow, with a method based on Norman Ramsey's [Beyond Relooper](https://doi.org/10.1145/3547621). The cases become the arms of one `match`, and code that several of them share comes after it. This takes the largest function in SQLite from more than 190 levels down to 42. If the result is still too deep, the converter emits a state machine that uses a `match` to jump between numbered blocks.

## Memory

By default each 32-bit linear memory reserves 4 GiB + 16 MiB of address space. The generated functions pass it on as a slice in two registers. Any 32-bit address plus a constant offset of up to 8 MiB lies within that slice, so the Blood compiler can remove almost all bounds checks. Physical memory is only used for pages that the program touches.

With [`--shared`](threads.md), each shared memory reserves exactly its maximum size, once for all attached instances. The lock gives each operation a slice that ends at the current page count. This works for both address widths and lets different packages use the same memory even if they specify different limits.

In the same mode each private memory reserves its own maximum per instance, with a floor of 128 MiB. A declared maximum of zero needs no buffer. The floor avoids clearing the full buffer on each reuse of a small allocation. For an imported private memory the host can supply a lower maximum. A host function that receives memory 0 as a mutable slice must use the current page count for the accessible range. The object heap keeps its separate reservation.

In a [test with 16 instances](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52914753475), each had a two-page and a four-page private buffer and shared one page with the others. The 32 private reservations fell from 128.5 GiB to 4 GiB in total. Both Linux runners could then run the program with an 8 GiB address space limit. Across 21 runs on a [Xeon 6975P-C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52914753475/job/163820436608), the median time for 32 batches fell from 10.46 to 8.32 ms, instructions from 1.282 to 1.279 million, and peak resident memory stayed at 2.40 MB.

A module may have several memories. Without `--shared`, when all addresses are 32 bits wide, each additional memory reserves 4 GiB + 16 MiB per instance. Looking it up in the instance costs a few more instructions between two calls. Use `write_bytes_1`, `read_bytes_1` and `memory_pages_1` for memory 1, and so on. Only a private memory 1 also offers `bytes_1`. Such a module keeps its own `malloc`.

A memory with 64-bit addresses has no slice that covers them all. So every access compares its address with the end of what is reserved, which takes two instructions, unless LLVM sees that another comparison is enough. Without `--shared`, the reservation rounds up to a power of two, normally between 4 and 16 GiB, or 8 GiB if the module names no maximum. An initial size above the usual limit raises the reservation to fit it. `memory.grow` returns -1 beyond that. In Blood, addresses and lengths are `i64` for this memory. The module keeps its own `malloc`. [WASI](usage.md#wasi) requires a 32-bit memory 0. Two programs with such a memory, one with trees and one that finds the shortest routes, took 76–88% of the time that Wasmtime needs on each of the four processors that we tried, and 1.00–1.34 times as long as native code.

## Objects

The objects are in a second slice of 4 GiB, separate from the linear memory, so neither can damage the other. A reference is the address of an object, which begins with the number of its type. The types that extend another one have the numbers after it, so a cast compares one number with a range, however long the chain of types is.

The allocator fills a run of free space from both ends. Objects of at most 256 bytes go at the front and larger ones at the back. This keeps small nodes together even when a program makes a temporary array between each pair of nodes. When the run fills up, the collector (`runtime/objects.blood`) looks for lines of 256 bytes in which nothing has been reached, similar to [Immix](https://doi.org/10.1145/1375581.1375586). It needs no table of free objects.

The collector needs to find objects held by callers while other functions run. Blood does not expose the locations of local variables, so each caller saves live references in memory before a call that could trigger collection. [`roots.blood`](../converter/roots.blood) skips calls that cannot reach the collector, references that are no longer needed after the call and references already saved on every incoming path.

## How it is tested

The converter and harness are written in Blood. They use independent sources of expected results to check the translation.

- **Is the generated code right?** The official tests and random modules run through it, as described in the [test suite guide](compatibility.md#official-test-suite). The [Mutants workflow](https://github.com/kazhiramatsu/wasm2blood/actions/workflows/mutants.yml?query=branch%3Amain) checks that the unmodified converter passes, then applies the [known mistakes](../tests/mutants/) one at a time. Each must produce a wrong answer in at least one fixed test or ten random cases. A timeout or compiler crash does not count.
- **Do repeated imports refer to the same object?** Some random modules import a memory, a table and a mutable global twice each. Wasmtime links each pair to one object in a small host module. The generated code writes through one index and reads through the other. The harness compares the results and a hash of all exported memory. The module records the counter and whether a table entry is null in that memory.
- **Do workers see each other's writes?** [Tests with Blood workers](../harness/blood/sharing_tests.blood) cover concurrent increments, mixed 32-bit and 64-bit waits, addresses 4 GiB apart, page growth, message passing and host calls. Each random module has up to three memories. CI replays every nonempty combination of eligible shared memories on one worker. Each return value and the hash of every exported memory must still agree with Wasmtime.
- **Can an object disappear too soon?** For small heaps, `--collect-often` forces a collection before each allocation during execution. Random modules run this way both before and after restructuring the control flow. This matters for functions without a result, where restructuring can add an explicit `return`.
- **Does it refuse what is invalid?** It translates all test modules and 4,000 more with a few bytes changed. Whatever it accepts, [wasm-tools](https://github.com/bytecodealliance/wasm-tools) has to find valid, too, and the output must not depend on the number of threads.

Validation stops at the first unsupported instruction in a function. The converter can miss errors later in that function and never translates its body.
