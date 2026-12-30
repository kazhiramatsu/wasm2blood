// Wasmtime with its default settings, for the workloads in workloads.h. `PROGRAM compile MODULE OUT` turns a module into machine
// code before. Calls take the way with the least overhead that the C interface has.
#include <wasmtime.h>
#include "runtime.h"

static wasm_engine_t* engine;
static wasmtime_context_t* context;
static wasmtime_instance_t instance;
static wasmtime_memory_t memory;

static void check(wasmtime_error_t* error, wasm_trap_t* trap = nullptr)
{
	if(!error && !trap) { return; }
	wasm_byte_vec_t message;
	error ? wasmtime_error_message(error, &message) : wasm_trap_message(trap, &message);
	check(false, std::string(message.data, message.size));
}

static wasm_trap_t* host(void* answer, wasmtime_caller_t*, wasmtime_val_raw_t* values, size_t size)
{
	// The first value is the last argument's place as well as the result's.
	if(size) { values[0].i64 = 0; values[0].i32 = int32_t(intptr_t(answer)); }
	return nullptr;
}

static wasm_trap_t* environment(void*, wasmtime_caller_t*, wasmtime_val_raw_t* values, size_t)
{
	leaveEmpty(wasmtime_memory_data(context, &memory), values[0].i32, values[1].i32);
	values[0].i32 = 0;
	return nullptr;
}

// Only objects have to be turned on.
static wasm_engine_t* newEngine(bool objects)
{
	wasm_config_t* config = wasm_config_new();
	if(objects) { wasmtime_config_wasm_gc_set(config, true); wasmtime_config_wasm_function_references_set(config, true); }
	return wasm_engine_new_with_config(config);
}

#define COMPILES
static void compile(const char* from, const char* to)
{
	std::vector<uint8_t> bytes = readFile(from);
	wasmtime_module_t* module;
	check(wasmtime_module_new(newEngine(strstr(from, "objects.wasm") || strstr(from, "box2d.wasm")), bytes.data(), bytes.size(), &module));
	wasm_byte_vec_t code;
	check(wasmtime_module_serialize(module, &code));
	check(bool(std::ofstream(to, std::ios::binary).write(code.data, std::streamsize(code.size))), to);
}

static void load(const std::string& name)
{
	engine = newEngine(name == "objects" || name == "box2d");
	context = wasmtime_store_context(wasmtime_store_new(engine, nullptr, nullptr));
	wasmtime_module_t* module;
	check(wasmtime_module_deserialize_file(engine, ("wasmtime/" + name + ".bin").c_str(), &module));
	wasm_importtype_vec_t wanted;
	wasmtime_module_imports(module, &wanted);
	std::vector<wasmtime_extern_t> imports(wanted.size);
	for(size_t i = 0; i < wanted.size; ++i)
	{
		const wasm_functype_t* type = wasm_externtype_as_functype_const(wasm_importtype_type(wanted.data[i]));
		check(type, "an import that is not a function");
		const wasm_name_t* import = wasm_importtype_name(wanted.data[i]);
		std::string called(import->data, import->size);
		void* result = (void*)intptr_t(answer(called));
		imports[i].kind = WASMTIME_EXTERN_FUNC;
		wasmtime_func_new_unchecked(context, type, isEnvironment(called) ? environment : host, result, nullptr, &imports[i].of.func);
	}
	wasm_trap_t* trap = nullptr;
	wasmtime_error_t* error = wasmtime_instance_new(context, module, imports.data(), imports.size(), &instance, &trap);
	check(error, trap);
	wasmtime_extern_t item;
	check(wasmtime_instance_export_get(context, &instance, "memory", 6, &item) && item.kind == WASMTIME_EXTERN_MEMORY, "no memory");
	memory = item.of.memory;
}

struct Export
{
	wasmtime_func_t function;

	Export(const char* name)
	{
		wasmtime_extern_t item;
		check(wasmtime_instance_export_get(context, &instance, name, strlen(name), &item) && item.kind == WASMTIME_EXTERN_FUNC, name);
		function = item.of.func;
	}

	template<typename... Args> int32_t operator()(Args... args) const
	{
		wasmtime_val_raw_t values[sizeof...(args) + 1] = {};
		size_t n = 0;
		((values[n++].i32 = int32_t(args)), ...);
		wasm_trap_t* trap = nullptr;
		wasmtime_error_t* error = wasmtime_func_call_unchecked(context, &function, values, sizeof...(args) + 1, &trap);
		if(error || trap) { check(error, trap); }
		return values[0].i32;
	}
};

static uint8_t* data(int32_t address) { return wasmtime_memory_data(context, &memory) + uint32_t(address); }

#include "workloads.h"
