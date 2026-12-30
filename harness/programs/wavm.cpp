// WAVM, for the workloads in workloads.h. `wavm compile` has already turned the modules into machine code.
#include <WAVM/IR/Module.h>
#include <WAVM/IR/Types.h>
#include <WAVM/Runtime/Intrinsics.h>
#include <WAVM/Runtime/Runtime.h>
#include <WAVM/WASM/WASM.h>
#include "runtime.h"

using namespace WAVM;
using namespace WAVM::Runtime;

static Compartment* compartment;
static Context* context;
static Instance* instance;
static Memory* memory;

static I32 zero(ContextRuntimeData*) { return 0; }
static F64 zeroF64(ContextRuntimeData*) { return 0; }
static I32 noFile(ContextRuntimeData*) { return -44; }
static I32 noEnvironment(ContextRuntimeData*) { return 52; }

static void* host(const std::string& name, const IR::FunctionType& type)
{
	switch(answer(name))
	{
	case -44: return (void*)&noFile;
	case 52: return (void*)&noEnvironment;
	default: return type.results().size() && type.results()[0] == IR::ValueType::f64 ? (void*)&zeroF64 : (void*)&zero;
	}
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

#include "workloads.h"
