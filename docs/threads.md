# Shared memory and workers

[Back to wasm2blood](../README.md)

Use `wasm2blood bank.wasm --shared -o bank` to let Blood workers use the same linear memory. Declare or import at least one memory as `shared`. Shared memories can have any index and use 32-bit or [64-bit addresses](how-it-works.md#memory) in the same module. The host starts the workers and creates one instance per worker. Each instance has its own globals, tables, object heap and all the other memories.

The [counter example in the README](../README.md#threads) shows the module and its caller. The exported function atomically increments the counter at byte zero and returns the old value.

With [`--host-state TYPE`](usage.md#host-state), each worker also owns its host state. Use `new(move state)` or `new_in(memory, move state)`. Where the examples call `close_instance(move i)`, call `into_data(move i)` to release the memory shares and recover that worker's state.

## Sharing one memory across packages

To use one memory in different modules, generate one package with `--shared` and name it in the others. For example, put these three packages and your application in the same Blood workspace.

```sh
wasm2blood vault.wasm  --shared            -o vault
wasm2blood reader.wasm --shared-with vault -o reader
wasm2blood writer.wasm --shared-with vault -o writer
```

Pass the same handle from `vault.shared_memory(1, 2)` to `reader.new_in(memory)` and `writer.new_in(memory)`. A notification from either module can now wake a waiter in the other, even if the modules use different indices for the same memory. When upgrading, regenerate the package that owns the memory along with the clients so it provides the same lock and slice methods. The address width must match, the memory must have at least the requested initial size, and its maximum must fit each module's limit. `--shared-with` adds the dependency to a new `package.blood`. In an existing manifest, add `Dep { name: "vault", caps: [] }` to `deps` yourself.

## Sharing several memories

`new()` creates a fresh handle for each distinct shared memory. To attach a second instance, pass one handle per shared index to `new_in`, in increasing memory-index order. Omit the private memories. For repeated imports of the same memory, pass the same handle at each of its indices, for example `new_in(bus, bus)`. The constructor checks this before installing data. The first handle is `memory_handle(i)`. The others use their Wasm memory index as a suffix. Call `release()` once on each handle you obtain. Each instance keeps its own shares until you call `close_instance(move i)`.

In the [router example](../README.md#sharing-several-memories), translate the module with `wasm2blood router.wasm --shared -o router`. Memory 0 is private. Memory 1 is a 32-bit inbox and memory 2 is a 64-bit outbox.

The package that owns the handle type also offers `shared_memory_for(initial, maximum, wide)`. Set `wide` to `true` for memory64. The two-argument `shared_memory` uses the address width of that package's first shared memory. All handles passed to `new_in` must have the same owner package. Name that common owner in each client's `--shared-with` option.

Even two different import names can use the same handle if it meets both declarations. In that case growth and notifications are shared, active segments run in module order and overlapping copies use a single lock. For distinct handles a copy takes both locks in a fixed order, even when another worker copies in the opposite direction. The two wait queues stay independent.

## Custom shared memory backends

Use `wasm2blood module.wasm --shared-host -o out` when the host supplies its own lock-free or FFI-backed shared memory instead of the built-in mutex.

- `--shared-host` implies `--shared` and `--strict`, keeps the module's allocator and excludes `--shared-with`.
- Generated functions call the `_in` memory helpers and `atomic_fence()` directly without `with_mutex` lock groups or `_held` copies for shared memories.
- The converter writes `SharedMemory`, the `_in` access helpers and `atomic_fence()` into `shared_memory.blood`, defaulting to the standard mutex-backed implementation so the generated package compiles and runs immediately. Like `imports.blood` and `package.blood`, later runs do not overwrite `shared_memory.blood`.
- Ordinary Wasm loads and stores call `ld*_in` and `st*_in`, while Wasm atomic loads, stores, read-modify-writes and compare-exchanges call `ald*_in`, `ast*_in`, `rmw*_in` and `cas*_in`, and `atomic.fence` calls `atomic_fence()`. A custom `shared_memory.blood` can map ordinary accesses to relaxed operations, atomic accesses and fences to sequentially consistent operations, and bulk `copy_in`/`fill_in` to lock-free routines.
- Wait and notify instructions still call `SharedMemory.wait32_at`, `SharedMemory.wait64_at` and `SharedMemory.notify_at`.

## Access and synchronization

- For memory64, addresses and lengths in `read_bytes` and `write_bytes` are `i64`. Page counts in `shared_memory` and `memory_pages` are always `i32`. Waits and notifications use the full byte address. The handle methods `wait32_at`, `wait64_at` and `notify_at` take a `u64` byte address for either memory width.
- A module can mix address widths. For example, `(memory $bus 1 3 shared) (memory $scratch i64 1 2)` gives every worker access to the same 32-bit memory and a separate 64-bit buffer. Use `bytes_1`, `read_bytes_1`, `write_bytes_1` and `memory_pages_1` for this buffer. Growing it affects only the current instance.
- To keep WASI buffers private, use `(memory (export "memory") 1 2) (memory $bus i64 1 3 shared)`. Each worker gets its own memory 0 with the usual `bytes` view. Use `read_bytes_1`, `write_bytes_1` and `memory_pages_1` for the shared memory. There is no `bytes_1` view.
- `memory.copy` between memories checks both ranges before writing. A copy between shared and private memory holds the shared lock once for the whole transfer, in either direction. The private buffer belongs to the caller throughout.
- Each call to `new_in` installs the active data segments and runs the start function again. The constructor checks all handles first and initializes tables before writing memory. It applies active data segments in module order, overwriting zeros as well as nonzero bytes and preserving gaps. For one-time initialization, use passive segments and coordinate the workers.
- `new_in` checks each segment against the current size of the memory, even when the module declares it. A segment in the second page can fit after a worker grows the memory, even if `new()` would trap with just one page. An empty segment may start exactly at the end. If a segment is out of bounds, initialization traps. Earlier segments remain visible and the failing segment writes nothing.
- Each shared memory has a mutex protecting its bytes and page count. Consecutive scalar and SIMD loads, stores and atomic updates can share one lock. Each access still checks its bounds, including the width of a single SIMD lane. Atomic instructions also check alignment.
- A group ends before switching memories, calling a function, waiting, notifying or changing the page count. It can include a local choice (`select` or `if`) if both arms can run to completion under the same lock. Only the chosen arm of an `if` runs. With `--state-machines` the lock is always released before changing states.
- The [converter](../converter/emit.blood) limits each group to 64 statements of intermediate code, counting both arms of a conditional. A short loop may keep a lock across iterations if its only jump is a branch back to its start. An `if` in the loop can update different counters in the same memory. The loop tests the branch on every iteration and releases the lock within the same limit, even when polling for a write from another worker.
- `memory.atomic.wait32` and `wait64` release the mutex while asleep. They return 0 on notification, 1 on mismatch and 2 on timeout. `memory.atomic.notify` wakes up to the requested number of waiters at that byte address.
- Use `read_bytes` and `write_bytes` to copy under the lock. There is no `bytes` view of shared memory. Host functions receive `mut g: G`. When memory 0 is private, they also receive it as the first argument, `mut m: [u8]`. For the first shared memory, use `g.shared.state.with_mutex { mut lock => lock.access { mut ram, pages => use_bytes(mut ram) } }` in `imports.blood`. Use the memory index for later handles, for example `g.shared2` in the router above. Release the lock before waiting, locking another memory or calling back into Wasm. Use a fresh output directory when changing modes so old import stubs are not reused.
- `--shared` implies `--strict` and keeps the module's allocator. It excludes `--fast` and `--malloc-fns`. The host starts the workers. There is no built-in implementation of `wasi-threads` or `pthread_create`.
- [WASI](usage.md#wasi) calls and `wasmify.callback_invoke` always use memory 0. If it is shared, they release the memory lock before calling the host. For example, one worker can read the memory while another waits for input. The higher-level `protoc` plugin still expects ordinary instances.

## Concurrency tests and performance

The [concurrency tests](../harness/blood/sharing_tests.blood) include eight workers that each grow the same memory by one page. They wait at the same address with both widths, check each other's ordinary stores across 256 rounds, and verify that all 65,536 tickets on the first new page are issued exactly once. In another test, two workers take the same pair of handles in opposite orders, transfer messages across 256 rounds and check that notifying a different memory at the same address wakes nobody.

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
