// The workloads of bench.go, for a WebAssembly runtime. The file that includes this has to bring `load`, which makes an instance
// of a module that has already been compiled, since only running is compared; `Export`, a function of that instance to call;
// and `data`, which finds an address in its memory.
#pragma once
#include "runtime.h"

static uint64_t mix(uint64_t h, const uint8_t* bytes, size_t size)
{
	for(size_t i = 0; i < size; ++i) { h = (h ^ bytes[i]) * 1099511628211u; }
	return h;
}

static uint64_t fnv(const uint8_t* bytes, size_t size) { return mix(14695981039346656037u, bytes, size); }

static double best = 1e300;

template<typename F> static void timed(F f)
{
	auto start = std::chrono::steady_clock::now();
	f();
	std::chrono::duration<double, std::nano> took = std::chrono::steady_clock::now() - start;
	best = std::min(best, took.count());
}

template<typename Init, typename Final> static uint64_t hash(const char* module, int reps, size_t size, Init init, Final final)
{
	load(module);
	Export update("Hash_Update");
	int32_t p = Export("Hash_GetBuffer")();
	while(reps--)
	{
		for(int i = 0; i < 16384; ++i) { data(p)[i] = uint8_t(i * 7 + 3); }
		timed([&] {
			init(Export("Hash_Init"));
			for(int i = 0; i < 2048; ++i) { update(16384); }
			final(Export("Hash_Final"));
		});
	}
	return fnv(data(p), size);
}

static uint64_t zstd(int reps)
{
	std::vector<uint8_t> src = readFile("data/text.zst");
	load("zstd");
	Export allocate("malloc"), decompress("ZSTD_decompress");
	int32_t a = allocate(src.size());
	memcpy(data(a), src.data(), src.size());
	int32_t b = allocate(33554432), n = 0;
	while(reps--)
	{
		timed([&] { n = decompress(b, 33554432, a, src.size()); });
	}
	return fnv(data(b), uint32_t(n));
}

static uint64_t json(const char* file, int times, bool all, int reps)
{
	std::vector<uint8_t> src = readFile(file);
	load("cjson");
	Export("_initialize")();
	Export parse("parse"), sum("sum"), print("print"), del("del");
	int32_t s = Export("buf")(src.size());
	memcpy(data(s), src.data(), src.size());
	uint64_t h = 0;
	while(reps--)
	{
		timed([&] {
			for(int i = 0; i < times; ++i)
			{
				int32_t r = parse(s, src.size());
				h = uint32_t(sum(r));
				if(all) { h = h << 32 | uint32_t(print(r)); }
				del(r);
			}
		});
	}
	return h;
}

// Runs a script on a fresh database in memory. The answer is a hash of every value of every row.
static uint64_t sqlite(int reps)
{
	std::vector<uint8_t> script = readFile("data/queries.sql");
	load("sqlite");
	Export("emscripten_stack_init")();
	Export("__set_stack_limits")(Export("emscripten_stack_get_base")(), Export("emscripten_stack_get_end")());
	Export("__wasm_call_ctors")();
	Export allocate("malloc"), open("sqlite3_open"), prepare("sqlite3_prepare_v2"), step("sqlite3_step"), finalize("sqlite3_finalize"),
		close("sqlite3_close_v2"), count("sqlite3_column_count"), text("sqlite3_column_text"), size("sqlite3_column_bytes");
	int32_t start = allocate(script.size());
	memcpy(data(start), script.data(), script.size());
	int32_t name = allocate(16);
	memcpy(data(name), ":memory:", 9);
	int32_t out = allocate(8);
	auto word = [](int32_t p) {
		int32_t value;
		memcpy(&value, data(p), 4);
		return value;
	};
	uint64_t h = 0;
	while(reps--)
	{
		timed([&] {
			h = 14695981039346656037u;
			bool ok = open(name, out) == 0;
			int32_t db = word(out), next = start;
			while(ok && *data(next))
			{
				ok = prepare(db, next, -1, out, out + 4) == 0;
				int32_t statement = word(out);
				next = word(out + 4);
				int32_t state = statement ? step(statement) : 101;
				while(state == 100)
				{
					for(int32_t c = 0, n = count(statement); c < n; ++c)
					{
						int32_t value = text(statement, c);
						h = mix(h, data(value), uint32_t(size(statement, c)));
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

// One of the programs in simd.c, errors.cpp, tails.c, wide.c or objects.wat. All addresses in wide.c fit into 32 bits, too.
static uint64_t program(const char* module, const char* name, int reps)
{
	load(module);
	Export("_initialize")();
	Export("prepare")();
	Export run(name);
	while(reps--) { timed([&] { run(); }); }
	return fnv(data(Export("output")()), 1 << 18);
}

// The loops in simd_ops.c or relaxed_ops.c, each with its time and what it left.
static void loops(const char* module, int reps, int count, char** names)
{
	load(module);
	int32_t p = Export("output")();
	for(int i = 0; i < count; ++i)
	{
		Export run(names[i]);
		run(0);
		best = 1e300;
		for(int n = 0; n < reps; ++n) { timed([&] { run(1000); }); }
		printf("%s %.0f %llu\n", names[i], best, (unsigned long long)fnv(data(p), 8192));
	}
}

int main(int argc, char** argv)
{
#ifdef COMPILES
	if(argc == 4 && !strcmp(argv[1], "compile"))
	{
		compile(argv[2], argv[3]);
		return 0;
	}
#endif
	if(argc > 4 && !strcmp(argv[1], "loops"))
	{
		loops(argv[2], atoi(argv[3]), argc - 4, argv + 4);
		fflush(stdout);
		_Exit(0);
	}
	check(argc == 3, "usage: PROGRAM WORKLOAD REPETITIONS, or PROGRAM loops MODULE REPETITIONS LOOP...");
	std::string w = argv[1];
	int reps = atoi(argv[2]);
	uint64_t h = 0;
	auto none = [](Export f) { f(); };
	if(w == "sha256") { h = hash("hash_sha256", reps, 32, [](Export f) { f(256); }, none); }
	else if(w == "md5") { h = hash("hash_md5", reps, 16, none, none); }
	else if(w == "crc32") { h = hash("hash_crc32", reps, 4, [](Export f) { f(-306674912); }, none); }
	else if(w == "blake3") { h = hash("hash_blake3", reps, 32, [](Export f) { f(0); }, [](Export f) { f(32); }); }
	else if(w == "zstd") { h = zstd(reps); }
	else if(w == "sqlite") { h = sqlite(reps); }
	else if(w == "json") { h = json("data/large.json", 1, true, reps); }
	else if(w == "json_small") { h = json("data/small.json", 20000, false, reps); }
	else if(w == "parser" || w == "parser_errors") { h = program("errors", argv[1], reps); }
	else if(w == "interpreter" || w == "lexer") { h = program("tails", argv[1], reps); }
	else if(w == "tree" || w == "routes") { h = program("wide", argv[1], reps); }
	else if(w == "box2d") { h = program("box2d", argv[1], reps); }
	else if(w == "trees" || w == "formulas" || w == "words") { h = program("objects", argv[1], reps); }
	else { h = program("simd", argv[1], reps); }
	printf("%.0f %llu 0\n", best, (unsigned long long)h);
	fflush(stdout);
	_Exit(0);
}
