# wasm2blood

wasm2blood translates a WebAssembly module into a [Blood](https://blood-lang.org) source package. Compile a C, C++ or Rust library to Wasm, translate it, and call it from Blood like any other package, without FFI. Generated packages declare `caps: []`: they have no access to files, the network or the clock.

The idea comes from [wasm2go](https://github.com/goccy/wasm2go), which does the same for Go. A sister project, [blood-linux](https://github.com/kazhiramatsu/blood-linux), uses wasm2blood to run a Linux kernel inside an ordinary process.

> wasm2blood is a work in progress. See [What works](#what-works) for what it covers so far.

## Usage

You need Blood 0.0.28. wasm2blood is itself written in Blood:

```sh
cd converter
blood build --release -o wasm2blood
./wasm2blood zstd.wasm -o ../vendor/zstd
```

List the output directory in `workspace.blood` and add it to the dependencies in your `package.blood`:

```blood
Workspace {
    members: ["app", "vendor/zstd"]
}
```

```blood
deps: [Dep { name: "zstd", source: .Path { path: "../vendor/zstd" }, caps: [] }]
```

Every Wasm export is now a function in that package:

```blood
/// Decompresses a zstd frame that holds at most `limit` bytes.
fn decompress(packed: [u8], limit: i32) -> Vec<u8> {
    let i: zstd.Instance = zstd.new()
    let size: i32 = packed.len().to_i32()
    let from: i32 = zstd.malloc(mut i, size)
    let to: i32 = zstd.malloc(mut i, limit)
    zstd.write_bytes(mut i, from, packed)
    let written: i32 = zstd.ZSTD_decompress(mut i, to, limit, from, size)
    assert zstd.ZSTD_isError(mut i, written) == 0
    zstd.read_bytes(i, to, written)
}
```

- `new` creates an instance with its own memory. `write_bytes` and `read_bytes` copy data in and out. By default, `bytes` returns a view without copying. With `--strict`, all three functions check the range against the current size of the selected memory. A zero-length range can start at the very end. See [Threads](#threads) to share memory between instances.
- A Blood keyword or an export name already in use gets a trailing `_`, so `buf` becomes `buf_`. The converter shortens long names to fit Blood's 128-byte limit, including prefixes such as `set_` and any suffixes.
- If the module uses WASI, you decide what it gets; see [below](#wasi).
- For a host function that needs file access, pass `--fs-import MODULE:NAME` when generating a fresh package. The stub and its callers then require `std.sys.Fs`. See the [tsrs example](#checking-typescript-projects-with-tsrs).
- An exported global variable becomes a function that returns its value, and if it can change, there is another one that sets it: `set_NAME`.
- If the module imports other functions, wasm2blood writes stubs to `imports.blood` for you to fill in. Running it again never overwrites `imports.blood` or `package.blood`.
- Repeated imports of a function or an immutable global use one stub when the module, field and type agree. Distinct fields such as `v!` and `v?` get different stubs even though replacing punctuation would give both the name `v_`. If you have edited stubs for such a module, generate into an empty directory first and compare the names before moving over your changes.
- For an imported global variable, `imports.blood` has a function that returns its initial value, and for an imported memory or table one that returns its size at the start and the most that it may grow to.
- Within one instance, repeated imports of a memory, a table or a mutable global with the same module and field names refer to one object. The host supplies the initial value or sizes once. The declarations must agree on type, address width and sharing. Their size limits must overlap. For example, `(memory 1 4)` and `(memory 2 3)` together require at least two pages and allow at most three.

When you build your program, `blood build --release --lto thin` is worth a try. It made our SQLite and JSON workloads 5–7% faster and CRC-32 6% slower. The numbers below are without it.

`wasm2blood --help` lists all options.

### References

WebAssembly has references to functions and to things of the host. In Blood, both are plain numbers, and 0 is null. References to exceptions are the exceptions themselves:

- An `externref` is an `i64`. The module can only keep it, pass it on and compare it with null, so what a number stands for is up to you: an index into a `Vec` of your own, for example.
- A `funcref` is an `i32`. Your program can keep one that it got from the module and hand it back, but has no use for it otherwise. The same goes for references that say which type of function they are for.
- An `exnref` is an exception, a value of type `Exception`; see [below](#exceptions). `NO_EXCEPTION` is null.
- References to objects of the module are `i32`, too, but are only good for a limited time; see [Garbage collection](#garbage-collection).

Tables are part of the instance. The first table usually never changes, and then a call through it is a `match` over its entries, which Blood compiles into a jump. Calls through all other tables take one more step: the entry says which function to call.

### Exceptions

If an exception may leave an exported function, that function `fails { Exception }`:

```blood
let size = app.parse(mut i, at, len) catch {
    e => if e.tag == app.TAG_syntax_error { report(e.x0.to_i32()) } else { fail e }
}
```

- For each tag that the module imports or exports, there is a constant, `TAG_NAME`.
- The values of the exception are in `x0`, `x1` and so on, as raw bits. A `v128` takes two of them.
- Imported functions may throw, too. The stub in `imports.blood` says how. A `tag` that the module does not know is any other number but 0; only `catch_all` catches such an exception.
- After an exception, you can go on using the instance.

wasm2blood finds out which functions an exception may leave. Only calls of those cost more, two instructions each, and nothing is allocated for an exception. In a module without exceptions, everything stays as it was, and its imported functions cannot throw.

Throwing is cheap, too. A parser in C++ took this long on a Neoverse N2, in milliseconds:

| | wasm2blood | Wasmtime | Wasmer | C++, native |
|---|---|---|---|---|
| Lines without mistakes, so that nothing is thrown | 10.6 | 18.2 | 15.8 | 8.8 |
| Lines that mostly have a mistake, which is thrown and caught | 5.9 | 32.0 | 353.5 | 91.5 |

For your own programs, [wasi-sdk](https://github.com/WebAssembly/wasi-sdk) needs `-fwasm-exceptions` and `-lunwind`.

### Tail calls

Interpreters and state machines often have a function for each instruction or state, which hands over to the next one with a tail call. Blood has no such calls. wasm2blood makes loops of them instead, so the stack does not grow, however long they go on:

- A function that hands over to itself starts again.
- A function that only one place leads to is written in that place. A lexer becomes the loops that a person would write.
- All others that hand over to each other in a circle are the arms of one `match`, which picks the next one by its number. For calls through a table, that is the index in the table.

A tail call that does not lead back to where it came from is an ordinary call and a `return`.

Two programs in C took this long on a Neoverse N2, in milliseconds. The native ones use clang's `musttail`:

| | wasm2blood | Wasmer | Wasmtime | C, native |
|---|---|---|---|---|
| An interpreter with a function for each instruction | 26.8 | 30.0 | 90.9 | 22.8 |
| A lexer with a function for each state | 28.9 | 32.8 | 37.7 | 28.4 |

### Garbage collection

Compilers for languages such as Kotlin, Dart, Java and OCaml can leave their objects to WebAssembly. wasm2blood includes a collector written in Blood when a module uses objects or accepts `anyref` values from the host.

A reference to such an object, or an `anyref` in general, is an `i32`. The collector does not see the variables of your program, so a reference is only good **until you call the module again**, unless the module keeps the object itself. `hold` keeps it for you:

```blood
let list = app.new_list(mut i)
app.hold(mut i, list)
app.add(mut i, list, 5)
app.add(mut i, list, 6)
app.release(mut i, list)
```

- `from_host(mut i, value)` makes an `anyref` of a number that stands for something of yours, and `to_host(i, object)` gives you the number back. Zero means null. The module reserves numbers whose upper half is `0x8000_0000` for its own objects. Calling `from_host` may itself collect, so hold each reference you need while making the next one. Each `hold` needs a matching `release`.
- An instance reserves just under 3.25 GiB of address space for objects. Allocation traps if there is no contiguous space large enough for the next object.
- Collection pauses the instance and visits the objects still in use. Objects stay in place. After each collection, the allocator can take as much space again as the live objects occupy, plus 4 MiB. It charges the runs of free lines it actually takes, so small gaps between live objects do not force repeated collections.
- Programs built for browsers also need functions and strings from JavaScript. For each of them, `imports.blood` has a stub to fill in, and a comment with its name in the module. For a string, that is the string itself. See [Known limits](#known-limits) for large programs.

On a Neoverse N2, the four programs below gave the same answers in wasm2blood and Wasmtime. Each pair lists **wasm2blood / Wasmtime**, using the lowest value for each measure in [nine runs](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52797930729). The four share one executable, separate from the programs used to compare with wasm2go.

| Program | Time (ms) | Million instructions | Peak memory (MB) |
|---|---:|---:|---:|
| `trees` builds and discards binary trees | 16.9 / 27.4 | 212.7 / 338.4 | 8.7 / 33.8 |
| `formulas` simplifies and evaluates expressions | 14.2 / 68.5 | 143.2 / 778.3 | 6.7 / 17.4 |
| `words` counts occurrences of each word | 18.0 / 44.8 | 111.0 / 377.3 | 12.9 / 25.5 |
| `box2d` simulates a stack of falling boxes | 4.5 / 7.2 | 40.8 / 73.2 | 6.5 / 25.1 |

The first three also agree with their [C versions](tests/fixtures/src/objects.c). Box2D comes from JetStream, compiled from Java with J2CL. The [harness](harness/blood/box2d.blood) supplies the clock and sine function inside the module and compares the positions and velocities of the bodies.

### Threads

Use `wasm2blood bank.wasm --shared -o bank` to let Blood workers use the same linear memory. Declare or import at least one memory as `shared`. Shared memories can have any index and use 32-bit or [64-bit addresses](#memory) in the same module. The host starts the workers and creates one instance per worker. Each instance has its own globals, tables, object heap and all the other memories.

Here is the complete module in WebAssembly text format. Assemble it as `bank.wasm` and translate it with the command above. The exported function atomically adds one to a counter at byte zero and returns the old value.

```wat
(module
  (memory 1 3 shared)
  (func (export "increment") (result i32)
    (i32.atomic.rmw.add (i32.const 0) (i32.const 1))))
```

In [this example](harness/blood/sharing_tests.blood), the workers get 0 and 1 in either order. The counter starts at zero.

```blood
let memory = bank.shared_memory(1, 3) // initial and maximum size in 64 KiB pages
provide { std.tasks.PoolTasks } {
    let old = std.tasks.run_workers(2) { _ =>
        let i = bank.new_in(memory)
        let value = bank.increment(mut i)
        bank.close_instance(move i)
        value
    }
    assert old[0] + old[1] == 1
}
memory.release()
```

To use one memory in different modules, generate one package with `--shared` and name it in the others. For example, put these three packages and your application in the same Blood workspace.

```sh
wasm2blood vault.wasm  --shared            -o vault
wasm2blood reader.wasm --shared-with vault -o reader
wasm2blood writer.wasm --shared-with vault -o writer
```

Pass the same handle from `vault.shared_memory(1, 2)` to `reader.new_in(memory)` and `writer.new_in(memory)`. A notification from either module can now wake a waiter in the other, even if the modules use different indices for the same memory. When upgrading, regenerate the package that owns the memory along with the clients so it provides the same lock and slice methods. The address width must match, the memory must have at least the requested initial size, and its maximum must fit each module's limit. `--shared-with` adds the dependency to a new `package.blood`. In an existing manifest, add `Dep { name: "vault", caps: [] }` to `deps` yourself.

#### Sharing several memories

`new()` creates a fresh handle for each distinct shared memory. To attach a second instance, pass one handle per shared index to `new_in`, in increasing memory-index order. Omit the private memories. For repeated imports of the same memory, pass the same handle at each of its indices, for example `new_in(bus, bus)`. The constructor checks this before installing data. The first handle is `memory_handle(i)`. The others use their Wasm memory index as a suffix. Call `release()` once on each handle you obtain. Each instance keeps its own shares until you call `close_instance(move i)`.

For example, translate this module with `wasm2blood router.wasm --shared -o router`. Memory 0 is private. Memory 1 is a 32-bit inbox and memory 2 is a 64-bit outbox.

```wat
(module
  (memory 1 2)
  (memory $inbox 1 2 shared)
  (memory $outbox i64 1 3 shared)
  (func (export "relay")
    (memory.copy $outbox $inbox (i64.const 12) (i32.const 0) (i32.const 4))))
```

```blood
let sender = router.new()
let inbox = router.memory_handle(sender)
let outbox = router.memory_handle_2(sender)
let worker = router.new_in(inbox, outbox)
inbox.release()
outbox.release()
router.write_bytes_1(mut sender, 0, b"ping")
router.relay(mut worker)
router.close_instance(move worker)
assert router.read_bytes_2(sender, 12i64, 4i64) == b"ping"
router.close_instance(move sender)
```

The package that owns the handle type also offers `shared_memory_for(initial, maximum, wide)`. Set `wide` to `true` for memory64. The two-argument `shared_memory` uses the address width of that package's first shared memory. All handles passed to `new_in` must have the same owner package. Name that common owner in each client's `--shared-with` option.

Even two different import names can use the same handle if it meets both declarations. In that case growth and notifications are shared, active segments run in module order and overlapping copies use a single lock. For distinct handles a copy takes both locks in a fixed order, even when another worker copies in the opposite direction. The two wait queues stay independent.

#### Access and synchronization

- For memory64, addresses and lengths in `read_bytes` and `write_bytes` are `i64`. Page counts in `shared_memory` and `memory_pages` are always `i32`. Waits and notifications use the full byte address. The handle methods `wait32_at`, `wait64_at` and `notify_at` take a `u64` byte address for either memory width.
- A module can mix address widths. For example, `(memory $bus 1 3 shared) (memory $scratch i64 1 2)` gives every worker access to the same 32-bit memory and a separate 64-bit buffer. Use `bytes_1`, `read_bytes_1`, `write_bytes_1` and `memory_pages_1` for this buffer. Growing it affects only the current instance.
- To keep WASI buffers private, use `(memory (export "memory") 1 2) (memory $bus i64 1 3 shared)`. Each worker gets its own memory 0 with the usual `bytes` view. Use `read_bytes_1`, `write_bytes_1` and `memory_pages_1` for the shared memory. There is no `bytes_1` view.
- `memory.copy` between memories checks both ranges before writing. A copy between shared and private memory holds the shared lock once for the whole transfer, in either direction. The private buffer belongs to the caller throughout.
- Each call to `new_in` installs the active data segments and runs the start function again. The constructor checks all handles first and initializes tables before writing memory. It applies active data segments in module order, overwriting zeros as well as nonzero bytes and preserving gaps. For one-time initialization, use passive segments and coordinate the workers.
- `new_in` checks each segment against the current size of the memory, even when the module declares it. A segment in the second page can fit after a worker grows the memory, even if `new()` would trap with just one page. An empty segment may start exactly at the end. If a segment is out of bounds, initialization traps. Earlier segments remain visible and the failing segment writes nothing.
- Each shared memory has a mutex protecting its bytes and page count. Consecutive scalar and SIMD loads, stores and atomic updates can share one lock. Each access still checks its bounds, including the width of a single SIMD lane. Atomic instructions also check alignment.
- A group ends before switching memories, calling a function, waiting, notifying or changing the page count. It can include a local choice (`select` or `if`) if both arms can run to completion under the same lock. Only the chosen arm of an `if` runs. With `--state-machines` the lock is always released before changing states.
- The [converter](converter/emit.blood) limits each group to 64 statements of intermediate code, counting both arms of a conditional. A short loop may keep a lock across iterations if its only jump is a branch back to its start. An `if` in the loop can update different counters in the same memory. The loop tests the branch on every iteration and releases the lock within the same limit, even when polling for a write from another worker.
- `memory.atomic.wait32` and `wait64` release the mutex while asleep. They return 0 on notification, 1 on mismatch and 2 on timeout. `memory.atomic.notify` wakes up to the requested number of waiters at that byte address.
- Use `read_bytes` and `write_bytes` to copy under the lock. There is no `bytes` view of shared memory. Host functions receive `mut g: G`. When memory 0 is private, they also receive it as the first argument, `mut m: [u8]`. For the first shared memory, use `g.shared.state.with_mutex { mut lock => lock.access { mut ram, pages => use_bytes(mut ram) } }` in `imports.blood`. Use the memory index for later handles, for example `g.shared2` in the router above. Release the lock before waiting, locking another memory or calling back into Wasm. Use a fresh output directory when changing modes so old import stubs are not reused.
- `--shared` implies `--strict` and keeps the module's allocator. It excludes `--fast` and `--malloc-fns`. The host starts the workers. There is no built-in implementation of `wasi-threads` or `pthread_create`.
- [WASI](#wasi) calls and `wasmify.callback_invoke` always use memory 0. If it is shared, they release the memory lock before calling the host. For example, one worker can read the memory while another waits for input. The higher-level `protoc` plugin still expects ordinary instances.

#### Concurrency tests and performance

The [concurrency tests](harness/blood/sharing_tests.blood) include eight workers that each grow the same memory by one page. They wait at the same address with both widths, check each other's ordinary stores across 256 rounds, and verify that all 65,536 tickets on the first new page are issued exactly once. In another test, two workers take the same pair of handles in opposite orders, transfer messages across 256 rounds and check that notifying a different memory at the same address wakes nobody.

In an [eight-worker stress test](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52906981156), two indices named the same shared memory32. Workers copied values to a shared memory64 and back and checked their own private buffers. Across 108 runs on Linux ARM64, Linux x64 and macOS, all 7,077,888 tickets were unique within their runs, all 442,368 transfers preserved the values and 196,304 reported notifications matched the number of waits that returned 0.

A [second run](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52916342682) repeated both a shared and a private import by name. All 108 trials passed the same ticket and transfer checks. The number of notifications again matched the number of successful waits (194,026).

A [test of per-worker state](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52927670066) also imported the same mutable global and table twice. Each worker stored its own value and function before the barrier, then read the value and called the function through the other indices. All 221,184 pairs of checks passed across 108 trials on Linux ARM64, Linux x64 and macOS.

In [a loop that selects one of two counters](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52918593360/job/163833022987), two workers read 262,144 bytes in total and incremented one counter for each byte. On Linux ARM64, keeping the lock for up to six iterations cut the median time over 21 runs from 32.47 to 6.55 ms. Instructions fell from 62.99 to 13.68 million. Peak memory stayed at 2.02 MB. Both counters ended at 131,072 in every run.

Use `--shared` only when workers need to see the same bytes. On [macOS](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52905103026/job/163788930353), one worker took 2.14 ms with private memory (`--strict --keep-malloc`) and 11.93 ms with shared memory to decompress `words.zst` twice. Both used the module's allocator and returned the same output hash and page count. Times are medians of 21 runs each.

A branch to a Wasm `block` exits it. The first unconditional accesses inside the block can therefore use the same lock as the accesses just before it. For the two decompressions, this reduced lock acquisitions from 966,155 to 876,424. Over 21 runs per version, median time fell from 23.08 to 21.38 ms on [Linux ARM64](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52897277870/job/163763335179) and from 13.62 to 12.54 ms on an [EPYC 9V74](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52897277870/job/163763334856). On ARM64 the instruction count fell from 166.19 to 156.85 million.

A group can also start at an `if` when both arms begin with an access to the same shared memory. The converter checks the condition and both arms before taking the lock. With support for several memories, this reduced the count from 876,424 to 786,610 for the same two decompressions. In a separate comparison of 21 runs per version, the median on a [Neoverse N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52902605027/job/163780725299) fell from 23.52 to 20.46 ms and the instruction count from 163.48 to 153.52 million. The median on an [EPYC 9V74](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52902605027/job/163780724824) fell from 14.74 to 12.96 ms.

<details>
<summary>Copies between shared memories and updates on the second memory</summary>

A handle carries its address width and a stable number for ordering locks. A copy can compare the two numbers without locking either memory first. Each memory reserves room for one waiter and grows its queue on demand.

The table compares this layout with keeping the numbers under the locks and allocating the queue on first use. Each version ran 21 times on the same runner. Both copied from a shared memory32 to a shared memory64. Time covers the copy loop, while instruction counts and peak memory cover the entire process. All values are medians.

| CPU | Copies | Time before | Time after | Instructions before | Instructions after | Peak before | Peak after |
|---|---|---:|---:|---:|---:|---:|---:|
| [Neoverse N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52904125657/job/163785719705) | 200,000 × 4 B | 19.131 ms | 9.099 ms | 101.18 M | 55.38 M | 1.905 MB | 1.901 MB |
| Neoverse N2 | 2,048 × 128 KiB | 4.549 ms | 4.441 ms | 27.31 M | 26.84 M | 2.167 MB | 2.167 MB |
| [Xeon 6975P-C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52904125657/job/163785720008) | 200,000 × 4 B | 16.731 ms | 7.551 ms | 116.44 M | 64.04 M | 2.269 MB | 2.269 MB |
| Xeon 6975P-C | 2,048 × 128 KiB | 5.549 ms | 5.495 ms | 31.46 M | 30.92 M | 2.531 MB | 2.531 MB |

For two shared zstd decompressions, this layout reduced the median instruction count on a [Neoverse N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52905203838/job/163789275253) from 153.52 to 147.42 million, while time rose slightly from 21.07 to 21.25 ms. On a [Xeon 6975P-C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52905203838/job/163789275710) it reduced the count from 159.66 to 155.40 million and time from 15.82 to 15.58 ms.

In a separate test with two shared memories, the workers ran the counter in memory 1. Grouping consecutive accesses to that memory reduced the median for 65,536 updates by two workers from 66.64 to 2.28 ms on a [Neoverse N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52899019156/job/163768974297), with 117.94 and 4.67 million instructions. On an [EPYC 9V74](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52899019156/job/163768973979) the median fell from 20.36 to 1.16 ms. Each version ran 21 times on the same runner.

</details>

<details>
<summary>Grouping conditional branches and borrowing the visible bytes</summary>

The converter counts a conditional inside a group as part of the same lock. In a [counted run](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52891393811/job/163743982405), this freed room for more groups in large functions and reduced lock acquisitions for the two decompressions from 1,325,491 to 966,155. The table gives medians over 21 runs of each version. On the N2, the instruction count fell from 204.64 to 166.19 million.

| CPU | Time before | Time after | Peak before | Peak after |
|---|---:|---:|---:|---:|
| [Neoverse N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52892061914/job/163746217396) | 33.81 ms | 23.49 ms | 3.76 MB | 3.92 MB |
| [EPYC 9V74](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52892061914/job/163746217039) | 17.34 ms | 13.57 ms | 4.49 MB | 4.44 MB |

Allowing short conditional branches under the lock reduced the number of lock acquisitions in the same two decompressions from [4.21 million](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52879620202/job/163704860422) to 1.96 million. Each row below gives the medians of 21 alternating runs with one worker. All runs produced the same output hash and used 258 pages.

| CPU | Time before | Time with branches | Instructions before | Instructions with branches |
|---|---:|---:|---:|---:|
| [Neoverse N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52881130039/job/163709847941) | 103.80 ms | 50.92 ms | 512.21 M | 273.75 M |
| [Xeon 6975P-C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52881130039/job/163709848324) | 74.92 ms | 35.89 ms | 579.31 M | 301.10 M |

Keeping local expressions in the scalar loads and stores saved another 4% of the instructions in a separate comparison. Over 21 runs the median fell from 48.73 to 46.41 ms on a [Neoverse N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52885320569/job/163723883989) and from 35.28 to 33.61 ms on a [Xeon 6975P-C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52885320569/job/163723884358). Peak memory changed from 3.85 to 3.83 MB and from 4.59 to 4.61 MB respectively.

Borrowing the visible bytes directly inside the lock raised the number of groups that fit in one generated function from 96 to 224. Each lock still covers at most 64 statements. Over 21 runs, the same two decompressions took 46.27 ms before and 33.66 ms after on a [Neoverse N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52888792175/job/163735455181). The instruction count fell from 261.17 to 204.64 million and peak memory from 3.83 to 3.76 MB. On an [EPYC 9V45](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52888792175/job/163735455981), the median time fell from 29.77 to 21.83 ms and peak memory from 4.61 to 4.49 MB.

</details>

<details>
<summary>Grouping short loop iterations</summary>

These measurements compare shared memory before and after grouping short loop iterations. Each time is a median. The counter test makes 65,536 updates in total. The SIMD programs check the output hash against `--strict`.

| Work | Workers | Processor | Runs per version | Before | After |
|---|---:|---|---:|---:|---:|
| Counter | 2 | [Neoverse N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52857672555/job/163630993559) | 18 | 9.87 ms | 3.30 ms |
| 4,096 messages with wait and notify | 2 | Neoverse N2 | 18 | 91.07 ms | 90.65 ms |
| 200,000 atomic additions | 1 | [Neoverse N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52860190662/job/163639450100) | 21 | 3.79 ms | 0.34 ms |
| Counter | 2 | [EPYC 9V74](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52859344514/job/163636602936) | 21 | 4.13 ms | 1.71 ms |
| 4,096 messages with wait and notify | 2 | EPYC 9V74 | 21 | 64.58 ms | 67.86 ms |
| `dot8` | 1 | [Neoverse N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52858280314/job/163633016960) | 9 | 90.98 ms | 14.87 ms |
| `matmul` | 1 | Neoverse N2 | 9 | 158.08 ms | 58.18 ms |
| `dot8` | 1 | [Xeon 6975P-C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52858280314/job/163633017496) | 9 | 68.97 ms | 11.64 ms |
| `matmul` | 1 | Xeon 6975P-C | 9 | 105.35 ms | 44.06 ms |
| Decompress `words.zst` twice | 1 | [Neoverse N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52859344514/job/163636602669) | 21 | 103.65 ms | 106.99 ms |
| Decompress `words.zst` twice | 1 | [EPYC 9V74](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52859344514/job/163636602936) | 21 | 51.37 ms | 50.10 ms |

On the N2 the two-worker counter test went from 17.67 to 6.39 million instructions. The single worker adding to one counter went from 19.80 to 3.42 million.

For zstd the effect on time varied. In [another 21 runs on the N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52860190662/job/163639450100), the median fell from 103.64 to 96.23 ms. In both N2 measurements the instruction count went from 513.56 to 512.21 million. With a private memory and the same allocator (`--strict --keep-malloc`), the two decompressions took 2.40 ms on the N2 and 2.87 ms on the EPYC. All versions produced the same output hash and used 258 pages.

</details>

<details>
<summary>Earlier measurements of grouping within a single iteration</summary>

These [tests on an ARM Neoverse V3](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52839898462/job/163570597412) compare one lock per access with grouped accesses.

- Two workers wrote to separate addresses and incremented one common counter 65,536 times in total. Grouping cut the median time from 62.86 to 20.62 ms over 18 runs.
- When two workers took turns sending and receiving 4,096 messages with `wait` and `notify`, the median barely changed, from 70.01 to 69.10 ms over 18 runs.
- One worker decompressed `words.zst` twice. Grouping cut the median time from 132.47 to 93.29 ms over 16 runs. With `--strict --keep-malloc` the same work took 1.63 ms. All versions used the same module and allocator, produced the same 394,954 bytes and used 258 pages.

In a [second comparison on the same CPU model](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52846783831/job/163594041761), we included atomic updates in these groups. The median for the two workers updating the counter fell from 19.44 to 8.32 ms over 18 runs. The number of instructions fell from 38.69 to 18.17 million. The median for the 4,096 messages changed little, from 66.35 to 66.10 ms.

With [`--state-machines` on a Neoverse N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52847766083/job/163597411546), grouping accesses within each state reduced the median time for the counter from 59.10 to 9.59 ms over 18 runs and the instruction count from 103.66 to 17.51 million. The lock is released before changing states.

We also measured seven SIMD programs with one worker and checked their output against `--strict`. Grouping vector accesses cut the median time for matrix multiplication over seven runs from 831.36 to 158.79 ms on a [Neoverse N2](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52849149799/job/163602106950) and from 511.26 to 92.67 ms on an [EPYC 9V45](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52849149799/job/163602107348). On the N2 the instruction count fell from 3.97 billion to 911 million. The `lines` function was unchanged. Over 18 runs its median time rose from 187.18 to 193.58 ms on the N2 and went from 128.45 to 128.34 ms on the EPYC.

</details>

Without `--shared`, an instance runs on one thread with its own memory. All atomic instructions are available without locking. A notification returns 0. A wait returns 1 on mismatch or 2 immediately for a finite timeout. An indefinite wait on a matching value traps.

### WASI

A module cannot touch anything outside of its memory by itself. If it uses WASI, the package has a service named `Wasi`, and every function that may come to it says `needs { Wasi }`. Callers provide a layer:

```blood
provide { app.Wasi.Nothing } { app.run(mut i) }
```

| Layer | Arguments, variables, input | Output | Clocks | Random numbers | `proc_exit` |
|---|---|---|---|---|---|
| `Wasi.Nothing` | none | is dropped | stand still | always the same | traps |
| `Wasi.Process` | those of this process | goes to this process's output | real | real | ends this process |

For anything in between, write a layer of your own: the service has nine functions and is at the top of `wasi.blood`. A layer that keeps something in a `let` of its own costs time, as each of these functions then gets one more parameter: about 5% for SQLite. The two layers above do not. Functions that do not come to WASI need no layer, so a library that only imports it for its error messages stays easy to call.

Files are separate. If the module can open any, `new` takes the directories that it may use, and the functions that may come to them also say `needs { std.sys.Fs }`:

```blood
let i = app.new([app.Directory { name: "/", path: "site" }, app.Directory { name: "/tmp", path: scratch, writable: true }])
provide { app.Wasi.Process } { app._start(mut i) }
app.close_files(mut i)
```

- The module sees nothing else: `..`, absolute names and symbolic links that lead out of a directory are refused. It also cannot change anything in a directory without `writable: true`.
- As files go through Blood's own service, `provide { std.sys.MemFs() }` keeps them in memory, for tests for example.
- `close_files` closes what the module has left open. Without directories, there is nothing to close.
- With [`--shared`](#threads), pass directories to `new` or `new_in(memory, directories)` for each instance. Sharing bytes gives another instance no file descriptors or directory permissions. For modules that can open files, `close_instance(move i)` needs `std.sys.Fs` and closes any remaining files itself.
- The converter looks at every name on the way before it opens a file. If **another program** replaces a directory by a symbolic link in between, the module can get out. So do not give it directories that somebody else can write to whom you do not trust.
- The time of the last access is always 0, and `fd_allocate` only makes a file longer, without reserving space.

WASI preview 1 uses memory 0 with 32-bit addresses. Other memories can have 64-bit addresses. If the module exports a memory as `memory`, that must be memory 0.

Of WASI preview 1, only sockets and `proc_raise` are missing, and `poll_oneoff` waits for nothing but time: to it, files are always ready. All 72 programs of the [official tests](https://github.com/WebAssembly/wasi-testsuite) pass. Modules for WASI 0.2 and later are components, which wasm2blood does not read.

CI also reruns the 72 programs with `--shared`. It marks the memory in a copy of each binary as shared and makes the implicit wasm32 maximum of 65,536 pages explicit where needed. The code, arguments, files, expected output and exit status stay the same. These runs use one worker. [Separate tests](harness/blood/sharing_tests.blood) check concurrent access during host calls.

### Libraries wrapped by wasmify

[wasmify](https://github.com/goccy/wasmify) turns C++ libraries into Wasm modules and describes their classes in a `.proto` file. The plugin for `protoc` in `wasmify/` makes a Blood package of that file, with a type for each class:

```sh
(cd wasmify && blood build --release -o ../protoc-gen-wasmify-blood)
wasm2blood library.wasm -o library_wasm
protoc --plugin=./protoc-gen-wasmify-blood --wasmify-blood_out=. --wasmify-blood_opt=name=library,wasm=library_wasm library.proto
```

```blood
let lib = library.Library.new()
let calculator = library.Calculator.new(mut lib)?
calculator.add_to_history(mut lib, 1.5)?
let history = calculator.get_history(mut lib)?
calculator.free(mut lib)
```

- The options are `name` for the new package, `wasm` for the one that wasm2blood has made, `wasi=false` if the module does not use WASI, and `files=true` if it can open files. `Library.new` then takes the [directories](#wasi).
- Objects live in the module until `free`. Nothing calls it for you.
- `main` has to provide `library_wasm.Wasi` and, if the library has callbacks, `library.Callbacks` with a layer for each kind of them, such as `library.LoggerCallbacks`. `library.LoggerCallbacks.Nothing` is for programs that do not make any. `Logger.from_callback(mut lib, number)` then makes an object whose methods are yours. They cannot call the library, which is waiting for them.
- The methods of base classes are there for derived classes, too, but only for the first base class of each. wasmify gives a method of the second one the address of the whole object, so that `set_price` might overwrite the name. For the same reason, do not use inherited methods if the derived class has virtual functions and the base class has none.
- A C++ exception ends the program: `imports.blood` has functions for it that you can fill in, but nothing can catch it.

Without the plugin, callbacks are a single function: the module imports `wasmify.callback_invoke`, for which wasm2blood writes a service, `Callbacks`. Its function gets the number of the object, the number of the method, and the request. The callback ABI uses unsigned 32-bit pointers and lengths even when memory 0 has 64-bit addresses. In that case both the request and answer must start within the first 4 GiB. A reply that is too long to fit in a 32-bit length returns 0 without calling `wasm_alloc`.

### Checking TypeScript projects with tsrs

The [Build tsrs workflow](https://github.com/kazhiramatsu/wasm2blood/actions/workflows/tsrs.yml) packages [tsrs 7.1.0](https://github.com/oxc-project/tsrs/tree/v7.1.0) for Linux ARM64 and x64. See [how to run the downloaded checker and how it compares with native tsrs](harness/TSRS.md).

In a Linux GitHub Actions job, `./harness.sh tsrs-build` builds the archive. To check a project directly, set `PROJECT` to the absolute path of a fixed, trusted source tree. The [read-only host](harness/tsrs/imports.blood) rejects symbolic links below the root and parent traversal. The first invocation builds the checker if necessary.

```sh
./harness.sh tsrs-run "$PROJECT" --noEmit --strict src/main.ts
BLOOD_THREADS=4 TSRS_FAST=1 ./harness.sh tsrs-run "$PROJECT" \
    --noEmit --strict src/main.ts --blood-next --noEmit --strict tests/check.ts
```

Separate independent checks with `--blood-next`. The [Blood worker pool](harness/tsrs/main.blood) gives each check its own instance and returns results in request order. One check still uses a single worker. `TSRS_FAST` and the tsrs flag `--fast` select the type checker preset. Both examples keep the original Wasm allocator.

## Performance

On our eight workloads, the generated code is faster than that of wasm2go v0.9.1 every time. It also needs less peak memory and executes fewer instructions. This holds for both modes of wasm2go: `-pure`, which writes Go source, and the default, which runs the Go compiler during translation and keeps its output as assembly.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../kpi/comparison-dark.svg">
  <img alt="Run time, peak memory and instructions of each workload, relative to wasm2go in -pure mode" src="../kpi/comparison-light.svg">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../kpi/goasm-dark.svg">
  <img alt="Run time, peak memory and instructions of each workload, relative to wasm2go in its default mode" src="../kpi/goasm-light.svg">
</picture>

This is how the ratios have changed since the first commit:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../kpi/progress-dark.svg">
  <img alt="Ratios to wasm2go from the first commit to the latest" src="../kpi/progress-light.svg">
</picture>

GitHub Actions repeats all measurements on every push to `main`. The [`kpi` branch](../../tree/kpi) holds the current numbers in [KPI.md](../kpi/KPI.md) and the data behind the charts in [history.tsv](../kpi/history.tsv).

### Compared with other runtimes and native code

[Wasmtime](https://github.com/bytecodealliance/wasmtime) and [Wasmer](https://github.com/wasmerio/wasmer) are two widely used runtimes. [WAVM](https://github.com/WAVM/WAVM) was the [fastest one in a recent benchmark](https://00f.net/2026/06/23/webassembly-runtimes-2026/) of Wasm without extensions, but has not changed since April 2026. All three compile ahead of time here, and only the execution counts.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../kpi/runtimes-dark.svg">
  <img alt="Run time and instructions of each workload on WAVM, Wasmer, Wasmtime and as native code, relative to wasm2blood" src="../kpi/runtimes-light.svg">
</picture>

wasm2blood is on par or faster in all eight workloads. "On par" means within 3% either way: that is where WAVM and Wasmer are for `sha256` and `blake3`, WAVM also for `md5`, `crc32` and `sqlite`, and Wasmtime for `crc32`.

- Wasmer 7.6.0 uses LLVM, its best compiler, and Wasmtime 52.0.1 its default settings.
- A call from the host into the module takes about 0.11 µs with Wasmer's C API and 0.02 µs with the other two. That is part of the time of every workload, but only matters for `json_small`, where it makes up about 7% of Wasmer's time.

The black marks show how much room is left. They stand for the same C source compiled with `clang -O3`, except for `zstd`, where they stand for the official source of the library, version 1.6.0. There is no mark for SQLite. The native zstd is much faster, probably because its 64-bit build reads 64 bits at a time and the Wasm version only 32.

### SIMD

Seven small programs written with SIMD instructions, and 50 loops that each repeat one kind of them, measure how well `v128` code is translated. Together, the loops use all 256 instructions, including the 20 of relaxed SIMD.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../kpi/simd-dark.svg">
  <img alt="Run time of each SIMD program on Wasmer, Wasmtime, WAVM and as native code, relative to wasm2blood" src="../kpi/simd-light.svg">
</picture>

- **Programs**: none is slower than in Wasmer or Wasmtime. For `matmul`, Wasmer is on par, and for `mesh`, Wasmtime is.
- **Loops**: on average, they take 0.41 times as long as in Wasmer and 0.95 times as long as in Wasmtime. 40 of the 50 are at most 5% slower than in either of them, mostly on par with Wasmtime, because both use the same instructions of the processor.
- **Slower than Wasmtime**: `minmax_f32` and `minmax_f64` (about 3.1 times the time), `nearest` (2.3), `pairwise` (2.1), `q15mulr` (2.0), `relaxed_q15mulr` (1.8), `relaxed_minmax_f32` and `relaxed_minmax_f64` (1.3), `dot` (1.2) and `pminmax` (1.1). `nearest` also takes twice as long as in Wasmer. Blood has no operation for the instructions of the processor that these need, or, for `pminmax`, LLVM adds copies of registers that the source cannot prevent. [KPI.md](../kpi/KPI.md) gives the reason for each. We measure them again with each new release of Blood.

On ARM, the converter can test for equality at the end of a counting loop when the step is guaranteed to land on the bound. On [two Neoverse V3 runners](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52830550672), this cut the time for `relaxed_dot` from 0.48 to 0.40 ms, matching Wasmtime. It also cut the instruction count by 16.5%.

The measurements above are for ARM. For x64, translate with `--x64`. It selects different SIMD operations, keeps the original loop comparison and still produces a portable Blood package. The results depend on the processor.

- On an [AMD EPYC 9V74](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52804038959/job/163448585840), 47 of the 50 loops were within 5% of both runtimes or faster. The other three took longer than in Wasmtime. The time ratios were 2.84 for `nearest`, 2.06 for `relaxed_q15mulr` and 1.34 for `q15mulr`.
- On an [AMD EPYC 7763](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52835794763/job/163556680975), the same 47 met the limit. The ratios for the other three were 2.70, 2.10 and 1.37 respectively.
- On an [AMD EPYC 9V45](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52818441034/job/163497778810), 38 of 50 met that limit. In addition to those three, `mul_i64`, `abs_neg`, `popcnt`, `shift`, `extend`, `to_float`, `lanes_int`, `relaxed_swizzle` and `relaxed_to_int` exceeded it against at least one runtime.
- On an [Intel Xeon 6975P-C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52797109208/job/163424953076), 42 of 50 met the limit. In addition to the three on the 9V74, Wasmtime was more than 5% faster at `pairwise`, `pminmax`, `popcnt`, `abs_neg` and `splat`. On the 9V74 and 6975P-C, `store_lane` and `relaxed_to_int` took less time than in either runtime.
- On an [Intel Xeon Platinum 8573C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52852389348/job/163613016009), the same 42 loops met the limit. The `dot8` program took 1.04 times as long as in Wasmtime in that run.

After that run we changed how `--x64` computes dot products of signed bytes. A single 256-bit multiply-add can produce the sums for both halves of the input. On a [Xeon 6975P-C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52856524083/job/163627075739), the median time for `dot8` fell from 4.39 to 3.32 ms and the instruction count from 136.41 to 111.25 million. On an [EPYC 7763](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52856524083/job/163627076269) the median fell from 3.69 to 2.62 ms. We alternated the order over 11 pairs of runs. Each run timed the fastest of three calls, counted instructions for the whole process where available and checked the output hash.

For chains of `i64x2.mul`, `--x64` now keeps the two products in separate registers. On an [EPYC 9V45](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52882292101/job/163713710830), the median for `mul_i64` fell from 1.541 to 0.482 ms, compared with 0.555 ms in Wasmtime. On an [EPYC 9V74](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52882292101/job/163713711178) it fell from 1.118 to 0.563 ms, with Wasmtime at 0.535 ms. We rotated the order for 16 runs, taking the fastest of four calls per run. Callgrind counted 6.91 million instructions before and 4.36 million after for a single call including setup. Both versions matched the output hashes from Wasmer and Wasmtime.

For `f32x4.nearest` and `f64x2.nearest`, `--x64` now combines a rounded magnitude with just the input sign bit. This preserves negative zero. In 24 runs per version on a [Xeon 6975P-C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52906828397/job/163794528705), the median for the `nearest` loop fell from 0.980 to 0.889 ms and the process executed 42.53 million instructions, down from 46.62 million. The [ARM version](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52906828397/job/163794528300) kept the bit selection and took 1.203 ms and 37.33 million instructions for both versions.

### Translating and building

Translation alone is roughly 100 times faster than with wasm2go, or more. That comparison is not quite fair, though, because wasm2blood leaves the optimization to the Blood compiler. What you actually wait for is translation plus build. For zstd, with nothing cached except Go's compiled standard library, that takes:

| | wasm2blood | wasm2go `-pure` | wasm2go default |
|---|---:|---:|---:|
| Time | 2.5 s | **1.3 s** | 3.3 s |
| Peak memory | about 280–360 MB | **about 140 MB** | about 155 MB |

**`-pure` is faster here, and both modes of wasm2go need less memory.** The Blood compiler takes about 240 MB even for an empty program, or about 145 MB once it has built another project. Most of the rest goes into a single huge function in zstd, as wasm2blood does not split functions. The default mode of wasm2go spends about 3 s on compiling for two CPU architectures while it translates, so building a package that has already been translated is quicker.

The converter indexes imported objects by their original module and field names. It checks both names and the type on a match. When writing the initial sizes, it scans the imports once per kind. The following [translation measurements](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52924905040/job/163853567350) use one thread on a Neoverse N2. Each pair compares medians over 21 runs in rotating order. The output files were identical.

| Input | Time (ms) | Instructions (millions) | Peak RSS (MB) |
|---|---:|---:|---:|
| Kotlin Compose from JetStream | 383.18 → 312.20 | 3,755.41 → 2,788.49 | 23.99 → 24.12 |
| 1,024 shared memories and 1,024 mutable globals, each imported twice | 13.04 → 6.56 | 163.82 → 45.97 | 5.37 → 5.51 |
| 2,048 tables interleaved with 2,048 mutable globals | 19.83 → 4.59 | 303.68 → 27.37 | 4.72 → 4.79 |

The index uses some extra memory. In a [separate comparison](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52926817621/job/163859804388), indexing 4,096 distinct exception tags reduced translation from 40.97 to 2.87 ms and from 743.57 to 13.52 million instructions. Peak RSS rose from 4.45 to 4.53 MB. With 16 tags the difference in time was under 0.02 ms.

## What happens to `malloc`

| Option | `malloc` is | Use it for |
|---|---|---|
| (none) | replaced with an arena that reuses freed memory | normal use |
| `--fast` | replaced with a plain bump arena | code whose memory you manage yourself |
| `--keep-malloc` | left alone | comparing and debugging |

**By default**, wasm2blood replaces `malloc` only if that is known to be safe: it has to find all functions of the original allocator by their names, and nothing else may use it. The arena takes over `malloc`, `free`, `calloc`, `realloc`, `aligned_alloc`, `memalign` and `posix_memalign`. If the module uses another one, such as `malloc_usable_size`, it keeps its own `malloc`, and wasm2blood tells you why. If the module has no function names, pass the indices yourself, for example `--malloc-fns malloc=75,free=78,calloc=80,realloc=81`.

### The risks of `--fast`

`--fast` makes allocation as cheap as possible, but managing the memory becomes your job. On our JSON workloads it is only a few percent faster than the default, so try the default first. Use `--fast` only if you can rule out these problems:

1. **`free` does nothing.** Memory keeps growing until you call `arena_reset`.
2. **Using an old pointer after a reset corrupts data**, without any error.
3. **This includes pointers that the library itself holds on to.** If it keeps a cache in a global variable, for example, a reset breaks the cache.

```blood
let mark: i32 = cjson.arena_mark(i)
// ... handle one request ...
cjson.arena_reset(mut i, mark)
```

The damage never spreads beyond the linear memory of that instance. The rest of your program is safe.

## What works

The table covers WebAssembly 3.0 and several proposals. The [known limits](#known-limits) apply across features.

| Extension | Part of | Status | Notes |
|---|---|---|---|
| Sign extension | Wasm 2.0 | ✅ works | |
| Saturating conversions | Wasm 2.0 | ✅ works | |
| SIMD | Wasm 2.0 | ✅ works | all 236 instructions for `v128`, see [SIMD](#simd) |
| Bulk memory | Wasm 2.0 | ✅ works | |
| Multiple results | Wasm 2.0 | ✅ works | of functions and blocks, also parameters of blocks |
| Reference types | Wasm 2.0 | ✅ works | also several tables in a module; how the host sees references is described [below](#references) |
| Extended constant expressions | Wasm 3.0 | ✅ works | |
| Relaxed SIMD | Wasm 3.0 | ✅ works | all 20 instructions, among others for multiplication and addition in one step. `--strict` gives the results of the deterministic profile |
| Exceptions | Wasm 3.0 | ✅ works | `try_table` as well as the older `try` and `catch`, which many compilers still write; see [Exceptions](#exceptions). Their values may be anything but other exceptions |
| Threads | own proposal | 🟡 partly | all atomic instructions. With `--shared`, workers can share several 32-bit and 64-bit memories and keep others private. See [Threads](#threads) |
| Tail calls | Wasm 3.0 | ✅ works | loops without a growing stack, see [Tail calls](#tail-calls) |
| 64-bit memory | Wasm 3.0 | ✅ works | also tables with 64-bit indices; see [below](#memory) |
| Several memories | Wasm 3.0 | ✅ works | see [below](#memory) for the others than the first |
| Typed function references | Wasm 3.0 | ✅ works | a call of one is a `match` over the functions that it may be; see [References](#references) |
| Garbage collection | Wasm 3.0 | ✅ works | structures, arrays and `i31`, with a collector of its own; see [Garbage collection](#garbage-collection) |
| Wide arithmetic | own proposal | ✅ works | sums, differences and products with 128 bits, in one or two instructions of the processor for each half |

A test compares this table with what the converter does. WASI is not an extension; [this](#wasi) is what works of it.

If a module needs something that is not supported, wasm2blood stops and lists the functions concerned. With `--allow-unsupported`, it translates the rest, and those functions trap when called.

### Official test suite

The [official tests](https://github.com/WebAssembly/spec/tree/wg-3.0/test/core) for WebAssembly 3.0, together with those for [atomic instructions](https://github.com/WebAssembly/threads/blob/main/test/core/threads/atomic.wast) and [wide arithmetic](https://github.com/WebAssembly/wide-arithmetic/blob/main/test/core/wide-arithmetic.wast), contain 62,971 assertions. With `--strict`, wasm2blood runs [61,266 of them](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52917723132/job/163830181714) and passes them all. The others are out of scope because they

- test the text format, while wasm2blood only reads binaries (1,245),
- link several modules that share state or make several instances of one module (455, see below), or
- expect a stack overflow where Blood needs no stack (5, see below).

CI also runs the tests without `--strict`, to make sure that the default deviates from the specification only where the next section says so, and those for SIMD with `--x64`. In addition, it compares random modules with [Wasmtime](https://wasmtime.dev).

The [library tests](harness/blood/library_tests.blood) run the first two consumers from `instance.wast` unchanged against a fresh host. The eight assertions check whether distinct and repeated imports of globals, tables, memories and exception tags refer to different objects or to the same one. Running the full script also requires linking the original provider instances. The eight checks are outside the count above.

Separately, [the twelve multithreaded scripts](https://github.com/WebAssembly/threads/tree/cc535ada1aa21cfaa3cabf3ac73b89acef78a0a0/test/core/threads) run with [`--shared` and `--shared-with`](#threads). Each module becomes a separate Blood package. The [test harness](harness/blood/threads_tests.blood) starts and joins the workers, checks 11 return assertions and handles four expected failures to resolve an import in a thread's local registry. These checks are outside the count above.

The [shared memory tests](harness/blood/sharing_tests.blood) also replay 486 load and store assertions from 13 official SIMD scripts and our lane examples. The harness marks the memory in a copy of each binary as shared. It checks the same values and traps with ordinary control flow and again with `--restructure --state-machines --x64`.

Each mode also checks 552 results and traps from [memories](tests/scripts/memories.wast) and [wide](tests/scripts/wide.wast). The harness replays three self-contained modules with every nonempty combination of shared memories that have a declared maximum. These 13 layouts cover growth, copies between address widths and page counts that exceed 32 bits.

### Known limits

- **Out-of-bounds accesses**: by default, an access beyond `memory.size` does not trap if it still falls into the reserved range (see [Memory](#memory)). It cannot reach anything outside the instance, but the specification demands a trap. Neither does an atomic access whose address is not a multiple of its size. `--strict` follows the specification, but is slower: zstd and a large JSON document take about 1.7 times as long.
- **NaN**: by default, arithmetic on a signaling NaN may return a signaling NaN, which the specification does not allow. The same goes for the lanes of vectors, where the minimum and maximum may also return a NaN with other bits than the specification asks for. `--strict` prevents both.
- **Floating-point comparisons on ARM** can give a wrong answer when LLVM turns `if x > C { x } else { C }` into `fmaxnm` and `x` is a signaling NaN or the operands are zeros of opposite signs. The converter rewrites comparisons with literal constants. When only LLVM sees the constant, for example after inlining, `--strict` protects scalar comparisons. In every mode, `pmin` and `pmax` select the bits of the first operand on ties and unordered comparisons. The converter also protects ordered SIMD comparisons when a [single lane of their mask selects a scalar](tests/scripts/zeros.wast), including when a different lane contains infinity.
- **Sharing** across instances and packages applies to linear memories declared `shared` when using [`--shared` or `--shared-with`](#threads). Tables and global variables belong to one instance even if imported. A stub in `imports.blood` can call another package.
- **Endless recursion**: Blood compiles a call at the end of a function into a jump, and one of a function to itself into a loop. Endless recursion then may run forever instead of overflowing the stack. The specification permits this, as it leaves the maximum call depth to the implementation.
- **Huge circles of tail calls**: if more than 1,000 functions or 256 KiB of code hand over to each other in a circle, that is too much for one function of Blood. Those tail calls are ordinary calls, which may need stack.
- **Exception references** can keep objects alive, including references in the payload of a caught exception. The converter does not support `exnref` as a structure field or an array element.
- **Browser programs** need implementations of their JavaScript imports. The converter groups large sets of scalar globals by type and initializes them in batches. The [Dart](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52798349928/job/163429120988) and [Kotlin Compose](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52796549327/job/163423024102) examples from JetStream both built with generated stubs under a 13 GiB address space limit. These checks covered compilation only.
- **Large modules**: translating esbuild (14 MB of Wasm) takes little more than 0.1 s, but the result is 82 MB of source, which is a lot of work for the Blood compiler. For an earlier version of only 37 MB, `blood check` alone took about three and a half minutes and 10 GB of memory.
- **Linux with little memory**: reserving 4 GiB of address space can fail if `vm.overcommit_memory` is 0 and RAM and swap add up to less than 4 GiB, or if it is 2.

## How it works

The source is in `converter/`.

1. **Read** (`module.blood`, `validate.blood`, `calls.blood`): validate all functions in parallel, record which function calls which, drop functions that nothing uses, and choose small functions for Blood to inline.
2. **Build the IR** (`lower.blood`, `objects.blood`, `tails.blood`, `ir.blood`): turn each function into 16-byte nodes with 32-bit ids. They live in a bump arena that is emptied after every function.
3. **Rebuild deep nesting** (`structure.blood`): see below.
4. **Write** (`emit.blood`, `output.blood`): each output file is a job, and every thread takes the next one as soon as it is free. The output is the same for any number of threads.

Each thread has its own arena, list of calls and output buffer; the lists are merged at the end. We also tried sharing one arena and one list between all threads. For esbuild with four threads on Linux on ARM, that took 107 ms instead of 102 ms and 27% more instructions, but 37 MB of memory instead of 42 MB.

### Deep nesting

In Wasm, every case of a `switch` ends a block of its own, so a large `switch` is nested hundreds of blocks deep. Blood 0.0.28 accepts at most 93 nested `if`s. wasm2blood therefore rebuilds functions that nest too deeply from their control flow, with a method based on Norman Ramsey's [Beyond Relooper](https://doi.org/10.1145/3547621). The cases become the arms of one `match`, and code that several of them share comes after it. This takes the largest function in SQLite from more than 190 levels down to 42. If the result is still too deep, the function becomes a state machine: numbered pieces of code, with a `match` that jumps from one to the next.

### Memory

By default each 32-bit linear memory reserves 4 GiB + 16 MiB of address space. The generated functions pass it on as a slice in two registers. Any 32-bit address plus a constant offset of up to 8 MiB lies within that slice, so the Blood compiler can remove almost all bounds checks. Physical memory is only used for pages that the program touches.

With [`--shared`](#threads), each shared memory reserves exactly its maximum size, once for all attached instances. The lock gives each operation a slice that ends at the current page count. This works for both address widths and lets different packages use the same memory even if they specify different limits.

In the same mode each private memory reserves its own maximum per instance, with a floor of 128 MiB. A declared maximum of zero needs no buffer. The floor avoids clearing the full buffer on each reuse of a small allocation. For an imported private memory the host can supply a lower maximum. A host function that receives memory 0 as a mutable slice must use the current page count for the accessible range. The object heap keeps its separate reservation.

In a [test with 16 instances](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52914753475), each had a two-page and a four-page private buffer and shared one page with the others. The 32 private reservations fell from 128.5 GiB to 4 GiB in total. Both Linux runners could then run the program with an 8 GiB address space limit. Across 21 runs on a [Xeon 6975P-C](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52914753475/job/163820436608), the median time for 32 batches fell from 10.46 to 8.32 ms, instructions from 1.282 to 1.279 million, and peak resident memory stayed at 2.40 MB.

A module may have several memories. Without `--shared`, when all addresses are 32 bits wide, each additional memory reserves 4 GiB + 16 MiB per instance. Looking it up in the instance costs a few more instructions between two calls. Use `write_bytes_1`, `read_bytes_1` and `memory_pages_1` for memory 1, and so on. Only a private memory 1 also offers `bytes_1`. Such a module keeps its own `malloc`.

A memory with 64-bit addresses has no slice that covers them all. So every access compares its address with the end of what is reserved, which takes two instructions, unless LLVM sees that another comparison is enough. Without `--shared`, the reservation rounds up to a power of two, normally between 4 and 16 GiB, or 8 GiB if the module names no maximum. An initial size above the usual limit raises the reservation to fit it. `memory.grow` returns -1 beyond that. In Blood, addresses and lengths are `i64` for this memory. The module keeps its own `malloc`. [WASI](#wasi) requires a 32-bit memory 0. Two programs with such a memory, one with trees and one that finds the shortest routes, took 76–88% of the time that Wasmtime needs on each of the four processors that we tried, and 1.00–1.34 times as long as native code.

### Objects

The objects are in a second slice of 4 GiB, separate from the linear memory, so neither can damage the other. A reference is the address of an object, which begins with the number of its type. The types that extend another one have the numbers after it, so a cast compares one number with a range, however long the chain of types is.

The allocator fills a run of free space from both ends. Objects of at most 256 bytes go at the front and larger ones at the back. This keeps small nodes together even when a program makes a temporary array between each pair of nodes. When the run fills up, the collector (`runtime/objects.blood`) looks for lines of 256 bytes in which nothing has been reached, similar to [Immix](https://doi.org/10.1145/1375581.1375586). It needs no table of free objects.

The collector has to know which objects the functions still use that wait for a call. Blood does not say where it keeps its variables, so a function writes those references into memory before it calls another one that may collect. `roots.blood` keeps that rare: it finds out which functions can never lead to a collection, which references are needed after a call at all, and which of them are in their place already, for all ways that lead there.

### How it is tested

The converter and its harness are both written in Blood, and there is no second implementation to compare with. So the checks come from outside:

- **Is the generated code right?** The official tests and random modules run through it, as described [above](#official-test-suite). The [Mutants workflow](https://github.com/kazhiramatsu/wasm2blood/actions/workflows/mutants.yml?query=branch%3Amain) checks that the unmodified converter passes, then applies the [known mistakes](tests/mutants/) one at a time. Each must produce a wrong answer in at least one fixed test or ten random cases. A timeout or compiler crash does not count.
- **Do repeated imports refer to the same object?** Some random modules import a memory, a table and a mutable global twice each. Wasmtime links each pair to one object in a small host module. The generated code writes through one index and reads through the other. The harness compares the results and a hash of all exported memory. The module records the counter and whether a table entry is null in that memory.
- **Do workers see each other's writes?** [Tests with Blood workers](harness/blood/sharing_tests.blood) cover concurrent increments, mixed 32-bit and 64-bit waits, addresses 4 GiB apart, page growth, message passing and host calls. Each random module has up to three memories. CI replays every nonempty combination of eligible shared memories on one worker. Each return value and the hash of every exported memory must still agree with Wasmtime.
- **Can an object disappear too soon?** For small heaps, `--collect-often` forces a collection before each allocation during execution. Random modules run this way both before and after restructuring the control flow. This matters for functions without a result, where restructuring can add an explicit `return`.
- **Does it refuse what is invalid?** It translates all test modules and 4,000 more with a few bytes changed. Whatever it accepts, [wasm-tools](https://github.com/bytecodealliance/wasm-tools) has to find valid, too, and the output must not depend on the number of threads.

There is one known gap: the converter stops checking a function at the first instruction it does not support, so it misses errors after that point. Such functions are never translated.

## Development

The rule for every change: for both running and translating, wasm2blood **must be faster than both modes of wasm2go and need less peak memory**, even in the worst workload. CI fails if that is not the case, or if a tracked value gets worse than in the previous commit. GitHub's hosts differ in speed, so run times are compared with the latest commit measured on the same processor. The time and memory for translation plus build are recorded but not judged, as they mostly depend on the Blood compiler. The long-term goal is to match WAVM everywhere.

`harness.sh` downloads the pinned Blood compiler, builds the harness with it, and runs it. For the tests, you also need Go, clang and Git.

```sh
./harness.sh setup          # download the pinned tools and sample modules into .tools
./harness.sh check          # types, lints, worker tests and the official thread scripts
./harness.sh spec           # official WebAssembly tests (takes a few minutes)
./harness.sh wasi           # official tests for WASI
./harness.sh wasi --shared  # the same programs with shared memories
./harness.sh fuzz           # random modules, compared with Wasmtime
./harness.sh modules        # valid and damaged modules: does the converter refuse the right ones?
./harness.sh converter      # build the converter into target/converter
./harness.sh tsrs-build     # package the tsrs executable and Wasm module on Linux in GitHub Actions
./harness.sh sharing        # zstd and atomic updates with one or two workers
./harness.sh speed          # time the converter with different numbers of threads
./harness.sh measure        # measure and judge the KPIs, draw the charts
./harness.sh extensions     # measure only what uses SIMD, exceptions, tail calls, 64-bit memory or objects
./harness.sh definitions    # explain how each KPI is measured
./harness.sh blood          # is there a newer release of Blood? --update pins it
```

Run test suites, random tests, benchmarks and large builds on GitHub Actions. Locally, use `./harness.sh converter` to build the converter or `./harness.sh spec --mode strict NAME` to check a single script you just wrote.

The `fuzz --count N` command collects N modules with at least one result, exception or trap to check. If Wasmtime exhausts its stack on the first call, the harness replaces that module. If this happens later, the harness keeps the answers to the earlier calls.

Use `./harness.sh fuzz --mode shared` to replay each eligible random module once for each distinct memory with a declared maximum. All indices of the same imported memory switch to shared together. If several memories have a maximum, the harness also shares them all together. With three or more, it then leaves each one private in turn. The original binary stays intact. The harness compares the results and the contents of all exported memories, including the private ones, with Wasmtime. Add `--again` to replay the last batch. The `spec` command accepts `strict`, `normal`, `restructured`, `state_machines` and `x64` (SIMD scripts).

On GitHub Actions, run `./harness.sh sharing --rounds 21` to reproduce the [shared memory measurements](#concurrency-tests-and-performance). The harness rotates the order of nine workloads and reports medians.

| Workload | What the timer covers | What the harness checks |
|---|---|---|
| zstd with private or shared memory | Two decompressions of `words.zst` with the same Wasm binary and allocator, using `--strict --keep-malloc` or `--shared` | Output hash and page count |
| Updates with one or two workers | Worker startup and 65,536 atomic updates to one counter | Total and each worker's own words |
| Two counters with one or two workers | Worker startup and classifying 262,144 bytes by their low bit | Each counter ends at 131,072 |
| Copies between shared memory32 and memory64 | 200,000 copies of 4 bytes or 2,048 copies of 128 KiB | The destination matches the source after timing |
| 16 instances sharing a page | 32 batches, including creation, growth of two private buffers, transfers through the shared page, verification and closing | Every instance retains its own result |

Instruction counts and peak memory cover the entire process, including all workers. A missing instruction counter is reported as `unavailable`.

Blood is released almost daily. If there is a newer version than the pinned one, a daily run on GitHub Actions tests wasm2blood with it.

The harness keeps its caches small: it clears `target` when it exceeds 2 GB, and Blood's cache when it exceeds 1 GB.
