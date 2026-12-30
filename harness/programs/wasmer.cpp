// Wasmer, for the workloads in workloads.h. `wasmer compile --llvm` has already turned the modules into machine code: that is its
// best compiler, which its C library does not have.
#include <wasm.h>
#include <map>
#include "runtime.h"

static wasm_memory_t* memory;
static std::map<std::string, wasm_func_t*> functions;

struct Answer
{
	wasm_valkind_t kind;
	int32_t value;
};

static wasm_trap_t* host(void* to, const wasm_val_vec_t*, wasm_val_vec_t* results)
{
	if(results->size)
	{
		const Answer& answer = *(const Answer*)to;
		results->data[0].kind = answer.kind;
		results->data[0].of.i64 = 0;
		if(answer.kind == WASM_I32) { results->data[0].of.i32 = answer.value; }
	}
	return nullptr;
}

static wasm_trap_t* environment(void*, const wasm_val_vec_t* arguments, wasm_val_vec_t* results)
{
	leaveEmpty((uint8_t*)wasm_memory_data(memory), arguments->data[0].of.i32, arguments->data[1].of.i32);
	results->data[0].kind = WASM_I32;
	results->data[0].of.i32 = 0;
	return nullptr;
}

static void load(const std::string& name)
{
	wasm_store_t* store = wasm_store_new(wasm_engine_new());
	std::vector<uint8_t> file = readFile("wasmer/" + name + ".bin");
	wasm_byte_vec_t bytes;
	wasm_byte_vec_new(&bytes, file.size(), (const char*)file.data());
	wasm_module_t* module = wasm_module_deserialize(store, &bytes);
	check(module, name + " has not been compiled, or for something else");
	wasm_importtype_vec_t wanted;
	wasm_module_imports(module, &wanted);
	std::vector<wasm_extern_t*> items;
	for(size_t i = 0; i < wanted.size; ++i)
	{
		const wasm_functype_t* type = wasm_externtype_as_functype_const(wasm_importtype_type(wanted.data[i]));
		check(type, "an import that is not a function");
		const wasm_name_t* import = wasm_importtype_name(wanted.data[i]);
		const wasm_valtype_vec_t* results = wasm_functype_results(type);
		std::string called(import->data, import->size);
		Answer* to = new Answer{results->size ? wasm_valtype_kind(results->data[0]) : wasm_valkind_t(WASM_I32), answer(called)};
		items.push_back(wasm_func_as_extern(wasm_func_new_with_env(store, type, isEnvironment(called) ? environment : host, to, nullptr)));
	}
	wasm_extern_vec_t imports = {items.size(), items.data()};
	wasm_trap_t* trap = nullptr;
	wasm_instance_t* instance = wasm_instance_new(store, module, &imports, &trap);
	check(instance, name + " cannot be instantiated");
	wasm_exporttype_vec_t names;
	wasm_module_exports(module, &names);
	wasm_extern_vec_t exports;
	wasm_instance_exports(instance, &exports);
	for(size_t i = 0; i < exports.size; ++i)
	{
		const wasm_name_t* of = wasm_exporttype_name(names.data[i]);
		std::string key(of->data, of->size);
		if(wasm_func_t* function = wasm_extern_as_func(exports.data[i])) { functions[key] = function; }
		if(key == "memory") { memory = wasm_extern_as_memory(exports.data[i]); }
	}
	check(memory, "no memory");
}

struct Export
{
	const wasm_func_t* function;
	size_t results;

	Export(const char* name)
	{
		function = functions[name];
		check(function, name);
		results = wasm_func_result_arity(function);
	}

	template<typename... Args> int32_t operator()(Args... args) const
	{
		wasm_val_t arguments[sizeof...(args) + 1] = {}, result = {};
		size_t n = 0;
		((arguments[n].kind = WASM_I32, arguments[n++].of.i32 = int32_t(args)), ...);
		wasm_val_vec_t in = {sizeof...(args), arguments}, out = {results, &result};
		if(wasm_trap_t* trap = wasm_func_call(function, &in, &out))
		{
			wasm_message_t message;
			wasm_trap_message(trap, &message);
			check(false, std::string("a call failed: ") + message.data);
		}
		return result.of.i32;
	}
};

static uint8_t* data(int32_t address) { return (uint8_t*)wasm_memory_data(memory) + uint32_t(address); }

#include "workloads.h"
