// What the programs that run the workloads on a WebAssembly runtime have in common, before the part for the runtime.
#pragma once
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <iterator>
#include <string>
#include <vector>

static void check(bool ok, const std::string& what)
{
	if(!ok)
	{
		fprintf(stderr, "bench: %s\n", what.c_str());
		_Exit(1);
	}
}

static std::vector<uint8_t> readFile(const std::string& path)
{
	std::ifstream file(path, std::ios::binary);
	check(bool(file), path);
	return std::vector<uint8_t>(std::istreambuf_iterator<char>(file), {});
}

// The workloads need nothing from their host: no files, no environment, and a clock that stands still. The answer to the import
// `name`, whatever its type, is this number.
static int32_t answer(const std::string& name)
{
	if(name == "__syscall_openat") { return -44; }
	return name == "environ_sizes_get" ? 52 : 0;
}
