# Using a generated Blood package

[Back to wasm2blood](../README.md)

## Translate a module

To run the bundled program, use `./examples/zstd` at the repository root. It builds and runs a zstd example in `target/harness/example/`. To set up your own workspace, the following example assumes `app/` and `vendor/` are new directories under the repository root. It uses the same Wasm module as the quick start.

```sh
mkdir -p app vendor
./wasm2blood tests/fixtures/zstd.wasm --strict -o vendor/zstd
```

The remaining examples use the [standalone converter](#standalone-converter) on your `PATH`. Input and output paths are relative to your current directory. Pass `--strict` for bounds checks against the current memory size. Read the [known limits](compatibility.md#known-limits) before choosing a mode.

List the generated package in `workspace.blood` at the workspace root.

```blood
Workspace {
    members: ["app", "vendor/zstd"]
}
```

Declare the dependency in `app/package.blood`. The path is relative to that file.

```blood
Package {
    name: "app"
    version: "0.1.0"
    entry: "app.main"
    deps: [Dep { name: "zstd", source: .Path { path: "../vendor/zstd" }, caps: [] }]
}
```

Each exported Wasm function becomes a Blood function. Here is the decompression helper from the [complete example](../examples/zstd.blood).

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

Copy the [example program](../examples/zstd.blood) into `app`. Use the compiler downloaded by `./wasm2blood` to build it, then run it from the repository root so it can find the input file.

```sh
cp examples/zstd.blood app/main.blood
(cd app && ../.tools/bin/blood build app.main -o demo)
./app/demo
```

The program prints `394954 bytes`, the same as the [bundled example](../README.md#decompress-a-file).

## Standalone converter

The [checkout launcher](../wasm2blood) builds the converter and passes your arguments to it. To use the resulting binary directly, run the following commands from the repository root.

```sh
./wasm2blood --version
export PATH="$PWD/target/converter:$PATH"
wasm2blood --help
```

You can copy `target/converter/wasm2blood` to a directory already on your `PATH`. The binary translates modules without a Blood installation. Building a generated package requires Blood.

## Instances and imports

- `new` creates an instance with its own memory. `write_bytes` and `read_bytes` copy data in and out. By default, `bytes` returns a view without copying. With `--strict`, all three functions check the range against the current size of the selected memory. A zero-length range can start at the very end. See [Threads](threads.md) to share memory between instances.
- A Blood keyword or an export name already in use gets a trailing `_`, so `buf` becomes `buf_`. The converter shortens long names to fit Blood's 128-byte limit, including prefixes such as `set_` and any suffixes.
- For modules that use [WASI](#wasi), you choose which host services to provide.
- For a host function that needs file access, pass `--fs-import MODULE:NAME` when generating a fresh package. The stub and its callers then require `std.sys.Fs`. See the [host import test](../harness/blood/host_files_tests.blood) for direct and indirect calls.
- Each exported global has a getter. A mutable global also has a setter named `set_NAME`.
- If the module imports other functions, wasm2blood writes stubs to `imports.blood` for you to fill in. Running it again never overwrites `imports.blood` or `package.blood`.
- Repeated imports of a function or an immutable global use one stub when the module, field and type agree. Distinct fields such as `v!` and `v?` get different stubs even though replacing punctuation would give both the name `v_`. If you have edited stubs for such a module, generate into an empty directory first and compare the names before moving over your changes.
- For an imported global variable, `imports.blood` has a function that returns its initial value, and for an imported memory or table one that returns its size at the start and the most that it may grow to.
- Within one instance, repeated imports of a memory, a table or a mutable global with the same module and field names refer to one object. The host supplies the initial value or sizes once. The declarations must agree on type, address width and sharing. Their size limits must overlap. For example, `(memory 1 4)` and `(memory 2 3)` together require at least two pages and allow at most three.

When you build your program, `blood build --release --lto thin` is worth a try. It made our SQLite and JSON workloads 5–7% faster and CRC-32 6% slower. See the [performance comparisons](performance.md) for the build settings.

`wasm2blood --help` lists all options.

## Host state

Use `--host-state TYPE` when host functions need to remember something across calls. For example, this module calls a host counter once during initialization and again when you call `next`.

```wat
(module
  (import "env" "tick" (func $tick (result i32)))
  (func $init (drop (call $tick)))
  (start $init)
  (export "next" (func $tick)))
```

Save it as `counter.wat`, then run

```sh
wasm-tools parse counter.wat -o counter.wasm
wasm2blood counter.wasm -o counter --host-state Counter
```

Fill in `counter/imports.blood`. The converter creates the empty type and the function stub on the first run. If this file already exists, add the type yourself. Choose a local Blood type name starting with an uppercase letter, using up to 128 ASCII letters, digits and underscores.

```blood
namespace counter

pub struct Counter { value: i32 }

priv fn import_env_tick(mut m: [u8], mut g: G) -> i32 {
  g.host.value += 1
  g.host.value
}
```

In the [calling package](#translate-a-module), give each instance its own initial value.

```blood
let i = counter.new(counter.Counter { value: 10 })
assert counter.data(i).value == 11
counter.with_data_mut(mut i) { mut state => state.value *= 2 }
assert counter.next(mut i) == 23
let final_state = counter.into_data(move i)
assert final_state.value == 23
```

The API follows Wasmtime’s [`Store<T>`](https://docs.rs/wasmtime/latest/wasmtime/struct.Store.html#type-parameter-t) and [`Caller<T>`](https://docs.rs/wasmtime/latest/wasmtime/struct.Caller.html#method.data_mut). A Wasmtime store can hold many instances. Here the generated `Instance` owns one value, and host functions already receive the caller’s globals as `mut g: G`.

| In Wasmtime | In the generated Blood package |
|---|---|
| `Store::new(engine, state)` followed by instantiation | `new(move state)` installs the value before the Wasm start function and the reactor's `_initialize`. |
| `Caller::data` and `Caller::data_mut` | Read or update `g.host` in a host function. |
| `Store::data` and `Store::data_mut` | `data(i)` borrows the value. `with_data_mut(mut i)` gives a closure exclusive access. |
| `Store::into_data` | `into_data(move i)` consumes the instance and returns the owned value. |

With this option, `Instance` is linear. Call `into_data` once, even if you only want to discard an ordinary value. For resources such as `std.os.Fd`, use a `pub linear struct` and define its constructor and cleanup function in the same namespace. The caller is responsible for the returned resources. See the [file ownership test](../harness/blood/host_state_tests.blood).

With [shared memory](threads.md), pass the state after all memory handles in `new_in(memory, move state)`. Optional WASI directories come last in both constructors. `into_data` releases the instance's shares and closes any remaining WASI files, which requires `std.sys.Fs` for modules that can open files. Giving an instance host state grants no capabilities. Use `--fs-import` for a host function that needs file access.

## References

The generated API represents function and host references as numbers. Zero represents a null reference for both types.

- An `externref` is an `i64`. You decide what it represents, for example an index into a `Vec`. The module can store it, pass it on or compare it with null.
- A `funcref` is an `i32`. Your program can keep one that it got from the module and hand it back, but has no use for it otherwise. The same goes for references that say which type of function they are for.
- An `exnref` is a Blood [`Exception`](#exceptions). `NO_EXCEPTION` represents null.
- References to objects in the module are `i32` values with a [limited lifetime](#garbage-collection).

Each instance has its own tables. If the first table is immutable, a call through it becomes a `match` over its entries. Blood compiles that into a jump. Calls through other tables first read the entry to find the function to call.

## Exceptions

An export that can propagate an exception declares `fails { Exception }`. A caller can inspect the tag in a `catch` block.

```blood
let size = app.parse(mut i, at, len) catch {
    e => if e.tag == app.TAG_syntax_error { report(e.x0.to_i32()) } else { fail e }
}
```

- For each tag that the module imports or exports, there is a constant, `TAG_NAME`.
- The values of the exception are in `x0`, `x1` and so on, as raw bits. A `v128` takes two of them.
- Imported functions can throw. The stub in `imports.blood` shows how to do that. Use a nonzero tag unknown to the module for an exception that only `catch_all` can intercept.
- After an exception, you can go on using the instance.

wasm2blood finds out which functions an exception may leave. Only calls of those cost more, two instructions each, and nothing is allocated for an exception. In a module without exceptions, everything stays as it was, and its imported functions cannot throw.

The table shows elapsed time in milliseconds for a C++ parser on a Neoverse N2.

| | wasm2blood | Wasmtime | Wasmer | C++, native |
|---|---|---|---|---|
| Lines without mistakes, so that nothing is thrown | 10.6 | 18.2 | 15.8 | 8.8 |
| Lines that mostly have a mistake, which is thrown and caught | 5.9 | 32.0 | 353.5 | 91.5 |

For your own programs, [wasi-sdk](https://github.com/WebAssembly/wasi-sdk) needs `-fwasm-exceptions` and `-lunwind`.

## Tail calls

Interpreters and state machines often implement each instruction or state as a function that ends in a tail call. wasm2blood turns cycles of tail calls into loops to keep stack use bounded, subject to the [size limits](compatibility.md#known-limits).

- A function that hands over to itself starts again.
- A function that only one place leads to is written in that place. A lexer becomes the loops that a person would write.
- All others that hand over to each other in a circle are the arms of one `match`, which picks the next one by its number. For calls through a table, that is the index in the table.

A tail call that does not lead back to where it came from is an ordinary call and a `return`.

The table shows elapsed time in milliseconds for two C programs on a Neoverse N2. The native builds use Clang’s `musttail`.

| | wasm2blood | Wasmer | Wasmtime | C, native |
|---|---|---|---|---|
| An interpreter with a function for each instruction | 26.8 | 30.0 | 90.9 | 22.8 |
| A lexer with a function for each state | 28.9 | 32.8 | 37.7 | 28.4 |

## Garbage collection

Compilers for languages such as Kotlin, Dart, Java and OCaml can leave their objects to WebAssembly. wasm2blood includes a collector written in Blood when a module uses objects or accepts `anyref` values from the host.

An object reference, like any other `anyref`, is an `i32`. The collector cannot see references held by your program. Unless the module keeps the object alive, the reference is valid only **until you call the module again**. Use `hold` to keep an object across calls and `release` when you are done.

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
- Programs built for browsers also need functions and strings from JavaScript. For each of them, `imports.blood` has a stub to fill in, and a comment with its name in the module. For a string, that is the string itself. See [Known limits](compatibility.md#known-limits) for large programs.

On a Neoverse N2, the four programs below gave the same answers in wasm2blood and Wasmtime. Each pair lists **wasm2blood / Wasmtime**, using the lowest value for each measure in [nine runs](https://github.com/kazhiramatsu/wasm2blood/actions/runs/52797930729). The four share one executable, separate from the programs used to compare with wasm2go.

| Program | Time (ms) | Million instructions | Peak memory (MB) |
|---|---:|---:|---:|
| `trees` builds and discards binary trees | 16.9 / 27.4 | 212.7 / 338.4 | 8.7 / 33.8 |
| `formulas` simplifies and evaluates expressions | 14.2 / 68.5 | 143.2 / 778.3 | 6.7 / 17.4 |
| `words` counts occurrences of each word | 18.0 / 44.8 | 111.0 / 377.3 | 12.9 / 25.5 |
| `box2d` simulates a stack of falling boxes | 4.5 / 7.2 | 40.8 / 73.2 | 6.5 / 25.1 |

The first three also agree with their [C versions](../tests/fixtures/src/objects.c). Box2D comes from JetStream, compiled from Java with J2CL. The [harness](../harness/blood/box2d.blood) supplies the clock and sine function inside the module and compares the positions and velocities of the bodies.

## WASI

For modules that import WASI functions, wasm2blood generates a `Wasi` service. Functions that can reach it declare `needs { Wasi }`. Choose the layer at the call site.

```blood
provide { app.Wasi.Nothing } { app.run(mut i) }
```

| Layer | Arguments, variables, input | Output | Clocks | Random numbers | `proc_exit` |
|---|---|---|---|---|---|
| `Wasi.Nothing` | none | is dropped | stand still | always the same | traps |
| `Wasi.Process` | those of this process | goes to this process's output | real | real | ends this process |

You can also implement a custom layer using the nine service functions at the top of `wasi.blood`. Keeping state in a layer adds a parameter to each service call. That cost about 5% on SQLite. The two built-in layers carry no state. Functions that never reach WASI need no layer.

File access is separate. For modules that can open files, `new` takes a list of directories. Functions that may access them also declare `needs { std.sys.Fs }`.

```blood
let i = app.new([app.Directory { name: "/", path: "site" }, app.Directory { name: "/tmp", path: scratch, writable: true }])
provide { app.Wasi.Process } { app._start(mut i) }
app.close_files(mut i)
```

- The host rejects `..`, absolute names and symbolic links that lead outside the directory. Access is read-only unless you pass `writable: true`.
- As files go through Blood's own service, `provide { std.sys.MemFs() }` keeps them in memory, for tests for example.
- `close_files` closes what the module has left open. Without directories, there is nothing to close.
- With [`--shared`](threads.md), pass directories to `new` or `new_in(memory, directories)` for each instance. Sharing bytes gives another instance no file descriptors or directory permissions. For modules that can open files, `close_instance(move i)` needs `std.sys.Fs` and closes any remaining files itself. With [host state](#host-state), `into_data(move i)` performs this cleanup.
- The converter looks at every name on the way before it opens a file. If **another program** replaces a directory by a symbolic link in between, the module can get out. So do not give it directories that somebody else can write to whom you do not trust.
- The time of the last access is always 0, and `fd_allocate` only makes a file longer, without reserving space.

WASI preview 1 uses memory 0 with 32-bit addresses. Other memories can have 64-bit addresses. If the module exports a memory as `memory`, that must be memory 0.

WASI Preview 1 support excludes sockets and `proc_raise`. The `poll_oneoff` implementation waits for timers and treats files as always ready. All 72 programs in the [official tests](https://github.com/WebAssembly/wasi-testsuite) pass. wasm2blood cannot read components such as those produced for WASI 0.2.

CI also reruns the 72 programs with `--shared`. It marks the memory in a copy of each binary as shared and makes the implicit wasm32 maximum of 65,536 pages explicit where needed. The code, arguments, files, expected output and exit status stay the same. These runs use one worker. [Separate tests](../harness/blood/sharing_tests.blood) check concurrent access during host calls.

## Libraries wrapped by wasmify

[@goccy’s wasmify](https://github.com/goccy/wasmify) turns C++ libraries into Wasm modules and describes their classes in a `.proto` file. The [Blood plugin for protoc](../wasmify/) turns that file into a Blood package with a type for each class.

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
- A C++ exception in this wrapper ends the program. You can fill in the corresponding functions in `imports.blood`, but the wrapper cannot catch the exception.

Without the plugin, all callbacks use the same import, `wasmify.callback_invoke`. wasm2blood generates a `Callbacks` service whose function receives the number of the object, the number of the method, and the request. The callback ABI uses unsigned 32-bit pointers and lengths even when memory 0 has 64-bit addresses. In that case both the request and answer must start within the first 4 GiB. A reply that is too long to fit in a 32-bit length returns 0 without calling `wasm_alloc`.

## What happens to `malloc`

| Option | `malloc` is | Use it for |
|---|---|---|
| (none) | replaced with an arena that reuses freed memory | normal use |
| `--fast` | replaced with a plain bump arena | code whose memory you manage yourself |
| `--keep-malloc` | left alone | comparing and debugging |

**By default**, wasm2blood replaces `malloc` only when it can identify all allocator functions by name and verify that nothing else uses the original allocator. The arena takes over `malloc`, `free`, `calloc`, `realloc`, `aligned_alloc`, `memalign` and `posix_memalign`. If the module uses another one, such as `malloc_usable_size`, it keeps its own `malloc`, and wasm2blood tells you why. If the module has no function names, pass the indices yourself, for example `--malloc-fns malloc=75,free=78,calloc=80,realloc=81`.

### The risks of `--fast`

With `--fast`, you manage the lifetime of the arena. On our JSON workloads this saved only a few percent, so start with the default allocator. Check the following conditions before switching to `--fast`.

1. **`free` does nothing.** Memory keeps growing until you call `arena_reset`.
2. **Using an old pointer after a reset corrupts data**, without any error.
3. **This includes pointers that the library itself holds on to.** If it keeps a cache in a global variable, for example, a reset breaks the cache.

```blood
let mark: i32 = cjson.arena_mark(i)
// ... handle one request ...
cjson.arena_reset(mut i, mark)
```

The damage never spreads beyond the linear memory of that instance. The rest of your program is safe.
