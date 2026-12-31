// Comparison adapter for the pinned tsrs module only. The Blood harness compiles
// the module in the CI workspace before timing, then starts a fresh process per run.
#include <wasmtime.h>
#include <wasmtime/async.h>
#include <wasi.h>
#include <dirent.h>
#include <sys/stat.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <iterator>
#include <string>

static wasmtime_context_t* context;
static wasmtime_instance_t instance;
static wasmtime_memory_t memory;
static std::string root, staged;

static void require(bool ok, const char* message)
{
	if(!ok) { std::fprintf(stderr, "%s\n", message); std::exit(125); }
}

static void check(wasmtime_error_t* error, wasm_trap_t* trap = nullptr)
{
	if(!error && !trap) { return; }
	int status;
	if(error && wasmtime_error_exit_status(error, &status)) { std::exit(status); }
	wasm_byte_vec_t text;
	error ? wasmtime_error_message(error, &text) : wasm_trap_message(trap, &text);
	require(false, std::string(text.data, text.size).c_str());
}

static uint8_t* bytes(uint32_t off, size_t count)
{
	size_t limit = wasmtime_memory_data_size(context, &memory);
	require(off <= limit && count <= limit - off, "bad guest span");
	return wasmtime_memory_data(context, &memory) + off;
}

// Match the original Blood host's per-component lstat on these static sources.
static int32_t request(int op, const std::string& path)
{
	if((path != root && path.find(root + "/") != 0) || path.find('\0') != std::string::npos) { return -1; }
	struct stat info = {};
	std::string here = root;
	for(size_t start = root.size() + 1; start < path.size();) {
		size_t end = path.find('/', start);
		std::string part = path.substr(start, end - start);
		start = end == std::string::npos ? path.size() : end + 1;
		if(part.empty() || part == ".") { continue; }
		if(part == "..") { return -1; }
		here += "/" + part;
		if(lstat(here.c_str(), &info) || S_ISLNK(info.st_mode)) { return -1; }
	}
	staged.clear();
	if(op == 0) {
		if(!S_ISREG(info.st_mode) || info.st_size < 0 || info.st_size > INT32_MAX) { return -1; }
		std::ifstream input(here, std::ios::binary);
		staged.resize(info.st_size);
		if(!input.read(staged.data(), info.st_size)) { return -1; }
	} else if(op == 1) {
		if(lstat(here.c_str(), &info)) { return -1; }
		const char* kind = S_ISDIR(info.st_mode) ? "d " : S_ISREG(info.st_mode) ? "f " : "o ";
		staged = kind + std::to_string(info.st_size) + " " + std::to_string(info.st_mtim.tv_sec * 1000000000LL + info.st_mtim.tv_nsec);
	} else if(op == 2) {
		DIR* dir = opendir(here.c_str());
		if(!dir) { return -1; }
		while(auto* item = readdir(dir)) {
			if(!std::strcmp(item->d_name, ".") || !std::strcmp(item->d_name, "..")) { continue; }
			staged += item->d_type == DT_DIR ? 'd' : item->d_type == DT_REG ? 'f' : item->d_type == DT_LNK ? 'l' : 'o';
			staged += item->d_name;
			staged += '\0';
		}
		closedir(dir);
	} else if(op == 3) { staged = here; }
	else { return -1; }
	require(staged.size() <= INT32_MAX, "reply too long");
	return int32_t(staged.size());
}

static wasm_trap_t* fs(void*, wasmtime_caller_t*, wasmtime_val_raw_t* args, size_t)
{
	uint32_t n = args[2].i32;
	args[0].i32 = request(args[0].i32, std::string(reinterpret_cast<char*>(bytes(args[1].i32, n)), n));
	return nullptr;
}

static wasm_trap_t* take(void*, wasmtime_caller_t*, wasmtime_val_raw_t* args, size_t)
{
	std::memcpy(bytes(args[0].i32, staged.size()), staged.data(), staged.size());
	return nullptr;
}

static wasmtime_extern_t item(const char* name, wasmtime_extern_kind_t kind)
{
	wasmtime_extern_t value;
	require(wasmtime_instance_export_get(context, &instance, name, std::strlen(name), &value) && value.kind == kind, name);
	return value;
}

static int32_t call(const char* name, int32_t arg = 0)
{
	auto fn = item(name, WASMTIME_EXTERN_FUNC).of.func;
	wasmtime_val_raw_t x = {};
	x.i32 = arg;
	wasm_trap_t* trap = nullptr;
	auto* error = wasmtime_func_call_unchecked(context, &fn, &x, 1, &trap);
	check(error, trap);
	return x.i32;
}

int main(int argc, char** argv)
{
	auto* config = wasm_config_new();
	wasmtime_config_async_stack_size_set(config, 96u << 20);
	wasmtime_config_max_wasm_stack_set(config, 64u << 20);
	auto* engine = wasm_engine_new_with_config(config);
	wasmtime_module_t* module;
	const std::string cache = std::string(argv[0]) + ".bin";
	if(argc == 3 && !std::strcmp(argv[1], "--compile")) {
		std::ifstream file(argv[2], std::ios::binary);
		std::string data((std::istreambuf_iterator<char>(file)), std::istreambuf_iterator<char>());
		check(wasmtime_module_new(engine, reinterpret_cast<const uint8_t*>(data.data()), data.size(), &module));
		wasm_byte_vec_t code;
		check(wasmtime_module_serialize(module, &code));
		require(bool(std::ofstream(cache, std::ios::binary).write(code.data, code.size)), "writing module");
		return 0;
	}
	const char* dir = std::getenv("TSRS_BENCH_ROOT");
	require(dir && dir[0] == '/' && dir[1], "missing project root");
	root = dir;
	check(wasmtime_module_deserialize_file(engine, cache.c_str(), &module));
	auto* store = wasmtime_store_new(engine, nullptr, nullptr);
	context = wasmtime_store_context(store);
	auto* wasi = wasi_config_new();
	wasi_config_inherit_stdout(wasi);
	wasi_config_inherit_stderr(wasi);
	wasi_config_inherit_env(wasi);
	check(wasmtime_context_set_wasi(context, wasi));
	auto* linker = wasmtime_linker_new(engine);
	check(wasmtime_linker_define_wasi(linker));
	auto* a = wasm_functype_new_3_1(wasm_valtype_new_i32(), wasm_valtype_new_i32(), wasm_valtype_new_i32(), wasm_valtype_new_i32());
	auto* b = wasm_functype_new_1_0(wasm_valtype_new_i32());
	check(wasmtime_linker_define_func_unchecked(linker, "tsrs_host", 9, "fs", 2, a, fs, nullptr, nullptr));
	check(wasmtime_linker_define_func_unchecked(linker, "tsrs_host", 9, "fs_take", 7, b, take, nullptr, nullptr));
	wasm_trap_t* trap = nullptr;
	auto* error = wasmtime_linker_instantiate(linker, context, module, &instance, &trap);
	check(error, trap);
	memory = item("memory", WASMTIME_EXTERN_MEMORY).of.memory;
	std::string args = root + '\0' + '0';
	for(int i = 1; i < argc; ++i) { args += '\0'; args += argv[i]; }
	auto ptr = call("tsrs_input", int32_t(args.size()));
	std::memcpy(bytes(ptr, args.size()), args.data(), args.size());
	int rc = call("tsrs_run");
	wasm_functype_delete(a);
	wasm_functype_delete(b);
	wasmtime_linker_delete(linker);
	wasmtime_store_delete(store);
	wasmtime_module_delete(module);
	wasm_engine_delete(engine);
	return rc;
}
