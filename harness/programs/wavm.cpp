// Runs the workloads of bench.go on WAVM, from modules that `wavm compile` has already turned into
// machine code: only running is compared, not compiling.
#include <WAVM/IR/Module.h>
#include <WAVM/IR/Types.h>
#include <WAVM/Runtime/Intrinsics.h>
#include <WAVM/Runtime/Runtime.h>
#include <WAVM/WASM/WASM.h>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <iterator>
#include <string>
#include <vector>

using namespace WAVM;
using namespace WAVM::Runtime;

static Compartment* compartment;
static Context* context;
static Instance* instance;
static Memory* memory;

static void check(bool ok, const std::string& what)
{
	if(!ok)
	{
		fprintf(stderr, "wavm-bench: %s\n", what.c_str());
		_Exit(1);
	}
}

static std::vector<U8> readFile(const std::string& path)
{
	std::ifstream file(path, std::ios::binary);
	check(bool(file), path);
	return std::vector<U8>(std::istreambuf_iterator<char>(file), {});
}

// The workloads need nothing from their host: no files, no environment, and a clock that stands still.
static I32 zero(ContextRuntimeData*) { return 0; }
static F64 zeroF64(ContextRuntimeData*) { return 0; }
static I32 noFile(ContextRuntimeData*) { return -44; }
static I32 noEnvironment(ContextRuntimeData*) { return 52; }

static void* host(const std::string& name, const IR::FunctionType& type)
{
	if(name == "__syscall_openat") { return (void*)&noFile; }
	if(name == "environ_sizes_get") { return (void*)&noEnvironment; }
	return type.results().size() && type.results()[0] == IR::ValueType::f64 ? (void*)&zeroF64 : (void*)&zero;
}

static void load(const std::string& name)
{
	ModuleRef module;
	{
		IR::Module ir;
		std::vector<U8> bytes = readFile("wavm/" + name + ".wasm");
		WASM::LoadError error;
		check(WASM::loadBinaryModule(bytes.data(), bytes.size(), ir, &error), error.message);
		for(const IR::CustomSection& section : ir.customSections)
		{
			if(section.name == "wavm.precompiled_object") { module = loadPrecompiledModule(ir, section.data); }
		}
	}
	check(bool(module), name + " has not been compiled");
	compartment = createCompartment();
	context = createContext(compartment);
	ImportBindings imports;
	const IR::Module& ir = getModuleIR(module);
	for(const auto& import : ir.functions.imports)
	{
		IR::FunctionType type = ir.types[import.type.index];
		type = IR::FunctionType(type.results(), type.params(), IR::CallingConvention::intrinsic);
		Intrinsics::Module module;
		Intrinsics::Function function(&module, import.exportName.c_str(), host(import.exportName, type), type);
		imports.push_back(getInstanceExport(Intrinsics::instantiateModule(compartment, {&module}, "host"), import.exportName));
	}
	instance = instantiateModule(compartment, module, std::move(imports), "bench");
	memory = asMemory(getInstanceExport(instance, "memory"));
}

struct Export
{
	const Function* function;
	IR::FunctionType type;

	Export(const char* name)
	{
		Object* object = getInstanceExport(instance, name);
		check(object, name);
		function = asFunction(object);
		type = getFunctionType(function);
	}

	template<typename... Args> I32 operator()(Args... args) const
	{
		IR::UntaggedValue arguments[] = {IR::UntaggedValue(I32(args))..., IR::UntaggedValue(I32(0))};
		IR::UntaggedValue results[1] = {IR::UntaggedValue(I32(0))};
		check(type.params().size() == sizeof...(args), "wrong number of arguments");
		invokeFunction(context, function, type, arguments, results);
		return results[0].i32;
	}
};

static U8* data(I32 address) { return getMemoryBaseAddress(memory) + U32(address); }

static U64 mix(U64 h, const U8* bytes, size_t size)
{
	for(size_t i = 0; i < size; ++i) { h = (h ^ bytes[i]) * 1099511628211u; }
	return h;
}

static U64 fnv(const U8* bytes, size_t size) { return mix(14695981039346656037u, bytes, size); }

static double best = 1e300;

template<typename F> static void timed(F f)
{
	auto start = std::chrono::steady_clock::now();
	f();
	std::chrono::duration<double, std::nano> took = std::chrono::steady_clock::now() - start;
	best = std::min(best, took.count());
}

template<typename Init, typename Final> static U64 hash(const char* module, int reps, size_t size, Init init, Final final)
{
	load(module);
	Export update("Hash_Update");
	I32 p = Export("Hash_GetBuffer")();
	while(reps--)
	{
		for(int i = 0; i < 16384; ++i) { data(p)[i] = U8(i * 7 + 3); }
		timed([&] {
			init(Export("Hash_Init"));
			for(int i = 0; i < 2048; ++i) { update(16384); }
			final(Export("Hash_Final"));
		});
	}
	return fnv(data(p), size);
}

static U64 zstd(int reps)
{
	std::vector<U8> src = readFile("data/text.zst");
	load("zstd");
	Export allocate("malloc"), decompress("ZSTD_decompress");
	I32 a = allocate(src.size());
	memcpy(data(a), src.data(), src.size());
	I32 b = allocate(33554432), n = 0;
	while(reps--)
	{
		timed([&] { n = decompress(b, 33554432, a, src.size()); });
	}
	return fnv(data(b), U32(n));
}

static U64 json(const char* file, int times, bool all, int reps)
{
	std::vector<U8> src = readFile(file);
	load("cjson");
	Export("_initialize")();
	Export parse("parse"), sum("sum"), print("print"), del("del");
	I32 s = Export("buf")(src.size());
	memcpy(data(s), src.data(), src.size());
	U64 h = 0;
	while(reps--)
	{
		timed([&] {
			for(int i = 0; i < times; ++i)
			{
				I32 r = parse(s, src.size());
				h = U32(sum(r));
				if(all) { h = h << 32 | U32(print(r)); }
				del(r);
			}
		});
	}
	return h;
}

// Runs a script on a fresh database in memory. The answer is a hash of every value of every row.
static U64 sqlite(int reps)
{
	std::vector<U8> script = readFile("data/queries.sql");
	load("sqlite");
	Export("emscripten_stack_init")();
	Export("__set_stack_limits")(Export("emscripten_stack_get_base")(), Export("emscripten_stack_get_end")());
	Export("__wasm_call_ctors")();
	Export allocate("malloc"), open("sqlite3_open"), prepare("sqlite3_prepare_v2"), step("sqlite3_step"), finalize("sqlite3_finalize"),
		close("sqlite3_close_v2"), count("sqlite3_column_count"), text("sqlite3_column_text"), size("sqlite3_column_bytes");
	I32 start = allocate(script.size());
	memcpy(data(start), script.data(), script.size());
	I32 name = allocate(16);
	memcpy(data(name), ":memory:", 9);
	I32 out = allocate(8);
	auto word = [](I32 p) {
		I32 value;
		memcpy(&value, data(p), 4);
		return value;
	};
	U64 h = 0;
	while(reps--)
	{
		timed([&] {
			h = 14695981039346656037u;
			bool ok = open(name, out) == 0;
			I32 db = word(out), next = start;
			while(ok && *data(next))
			{
				ok = prepare(db, next, -1, out, out + 4) == 0;
				I32 statement = word(out);
				next = word(out + 4);
				I32 state = statement ? step(statement) : 101;
				while(state == 100)
				{
					for(I32 c = 0, n = count(statement); c < n; ++c)
					{
						I32 value = text(statement, c);
						h = mix(h, data(value), U32(size(statement, c)));
					}
					state = step(statement);
				}
				ok = ok && state == 101;
				finalize(statement);
			}
			close(db);
			if(!ok) { h = 0; }
		});
	}
	return h;
}

int main(int argc, char** argv)
{
	check(argc == 3, "usage: wavm-bench WORKLOAD REPETITIONS");
	std::string w = argv[1];
	int reps = atoi(argv[2]);
	U64 h = 0;
	auto none = [](Export f) { f(); };
	if(w == "sha256") { h = hash("hash_sha256", reps, 32, [](Export f) { f(256); }, none); }
	else if(w == "md5") { h = hash("hash_md5", reps, 16, none, none); }
	else if(w == "crc32") { h = hash("hash_crc32", reps, 4, [](Export f) { f(-306674912); }, none); }
	else if(w == "blake3") { h = hash("hash_blake3", reps, 32, [](Export f) { f(0); }, [](Export f) { f(32); }); }
	else if(w == "zstd") { h = zstd(reps); }
	else if(w == "sqlite") { h = sqlite(reps); }
	else if(w == "json") { h = json("data/large.json", 1, true, reps); }
	else if(w == "json_small") { h = json("data/small.json", 20000, false, reps); }
	else { check(false, "unknown workload " + w); }
	printf("%.0f %llu 0\n", best, (unsigned long long)h);
	fflush(stdout);
	_Exit(0);
}
