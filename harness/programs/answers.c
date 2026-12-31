// What Wasmtime answers, for `./harness.sh fuzz`: answers MODULE CALLS MEMORY [PROVIDER]
//
// CALLS is a file with one call per line: the export's name as `=` and hexadecimal digits, then an argument such as `i32:5`
// for each parameter, as the bits of the number. For each call, this prints the results in the same form, with spaces in between, and then a hash of
// the memories that are exported as MEMORY (names in the same form, one after another, or `-` for none). The first trap ends it, but not an exception:
// that gives `thrown`. PROVIDER, if present, supplies the imports from spectest.
// Prints `refused` if there is no instance.
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wasmtime.h>

static void fail(const char *why) {
  fprintf(stderr, "%s\n", why);
  exit(1);
}

static char *load(const char *path, size_t *size) {
  FILE *f = fopen(path, "rb");
  if (!f) fail(path);
  fseek(f, 0, SEEK_END);
  *size = ftell(f);
  rewind(f);
  char *text = malloc(*size + 1);
  if (fread(text, 1, *size, f) != *size) fail(path);
  fclose(f);
  text[*size] = 0;
  return text;
}

// Decodes a name in place and returns its length.
static size_t name(char *text) {
  size_t n = strlen(text) / 2;
  for (size_t i = 0; i < n; i++) {
    unsigned byte;
    sscanf(text + 1 + 2 * i, "%2x", &byte);
    text[i] = byte;
  }
  return n;
}

int main(int argc, char **argv) {
  if (argc != 4 && argc != 5) fail("usage: answers MODULE CALLS MEMORY [PROVIDER]");
  size_t size;
  char *wasm = load(argv[1], &size), *calls = load(argv[2], &(size_t){0});
  // Relaxed SIMD may give one of several results. This is the one that is the same everywhere.
  wasm_config_t *config = wasm_config_new();
  wasmtime_config_wasm_relaxed_simd_deterministic_set(config, true);
  wasmtime_config_wasm_exceptions_set(config, true);
  wasmtime_config_wasm_memory64_set(config, true);
  wasmtime_config_wasm_wide_arithmetic_set(config, true);
  wasmtime_config_wasm_function_references_set(config, true);
  wasmtime_config_wasm_gc_set(config, true);
  wasm_engine_t *engine = wasm_engine_new_with_config(config);
  wasmtime_context_t *context = wasmtime_store_context(wasmtime_store_new(engine, NULL, NULL));
  wasmtime_module_t *module;
  if (wasmtime_module_new(engine, (uint8_t *)wasm, size, &module)) fail("Wasmtime refuses the module");
  wasmtime_instance_t instance;
  wasm_trap_t *trap = NULL;
  if (argc == 5) {
    char *host = load(argv[4], &size);
    wasmtime_module_t *provider;
    wasmtime_linker_t *linker = wasmtime_linker_new(engine);
    if (wasmtime_module_new(engine, (uint8_t *)host, size, &provider) ||
        wasmtime_linker_module(linker, context, "spectest", 8, provider) ||
        wasmtime_linker_instantiate(linker, context, module, &instance, &trap) || trap)
      fail("Wasmtime could not link spectest");
    wasmtime_linker_delete(linker);
    wasmtime_module_delete(provider);
    free(host);
  } else if (wasmtime_instance_new(context, module, NULL, 0, &instance, &trap) || trap) {
    puts("refused");
    return 0;
  }
  wasmtime_extern_t memories[16];
  int hashed = 0;
  // A name may be empty.
  for (char *next, *text = argv[3]; text && *text == '='; text = next) {
    next = strchr(text + 1, '=');
    char *one = next ? strndup(text, next - text) : text;
    size_t n = name(one);
    if (hashed == 16 || !wasmtime_instance_export_get(context, &instance, one, n, &memories[hashed++])) fail("no memory");
  }
  for (char *rest, *line = strtok_r(calls, "\n", &rest); line; line = strtok_r(NULL, "\n", &rest)) {
    char *more, *function = strtok_r(line, " ", &more);
    wasmtime_extern_t item;
    size_t n = name(function), count = 0;
    if (!wasmtime_instance_export_get(context, &instance, function, n, &item) || item.kind != WASMTIME_EXTERN_FUNC) fail("no such function");
    wasmtime_val_t values[64], results[64];
    for (char *word; (word = strtok_r(NULL, " ", &more)); count++) {
      uint64_t bits = strtoull(word + 4, NULL, 10);
      wasmtime_val_t *v = &values[count];
      if (strstr(word, "ref:")) {
        // Something of the host is a number, and stands for itself plus one, as 0 is null. The only function or exception that can be
        // given is null, and the only things of the module are numbers.
        char *text = strchr(word, ':') + 1;
        if (*word == 'a' || *word == 'i') {
          v->kind = WASMTIME_ANYREF;
          if (*word == 'a') wasmtime_anyref_set_null(&v->of.anyref);
          else wasmtime_anyref_from_i31(context, strtoul(text, NULL, 10), &v->of.anyref);
          continue;
        }
        v->kind = *word == 'f' ? WASMTIME_FUNCREF : word[2] == 'n' ? WASMTIME_EXNREF : WASMTIME_EXTERNREF;
        if (*word == 'f') wasmtime_funcref_set_null(&v->of.funcref);
        else if (word[2] == 'n') wasmtime_exnref_set_null(&v->of.exnref);
        else if (!strcmp(text, "null")) wasmtime_externref_set_null(&v->of.externref);
        else if (!wasmtime_externref_new(context, (void *)(strtoull(text, NULL, 10) + 1), NULL, &v->of.externref)) fail("no reference");
        continue;
      }
      if (!strncmp(word, "i32", 3)) v->kind = WASMTIME_I32, v->of.i32 = (int32_t)bits;
      else if (!strncmp(word, "i64", 3)) v->kind = WASMTIME_I64, v->of.i64 = (int64_t)bits;
      else if (!strncmp(word, "f32", 3)) v->kind = WASMTIME_F32, memcpy(&v->of.f32, &(uint32_t){bits}, 4);
      else if (!strncmp(word, "f64", 3)) v->kind = WASMTIME_F64, memcpy(&v->of.f64, &bits, 8);
      else {
        // Two numbers with a comma in between, the lower half first.
        char *next;
        uint64_t halves[2] = {strtoull(word + 5, &next, 10)};
        halves[1] = strtoull(next + 1, NULL, 10);
        v->kind = WASMTIME_V128, memcpy(&v->of.v128, halves, 16);
      }
    }
    wasm_functype_t *type = wasmtime_func_type(context, &item.of.func);
    size_t given = wasm_functype_results(type)->size;
    if (given > 64) fail("too many results");
    wasmtime_error_t *error = wasmtime_func_call(context, &item.of.func, values, count, results, given, &trap);
    wasmtime_exnref_t exception;
    int thrown = wasmtime_context_take_exception(context, &exception);
    if (error && !thrown) fail("the call is refused");
    if (thrown) {
      puts("thrown");
      trap = NULL;
      given = 0;
    } else if (trap) {
      wasmtime_trap_code_t code;
      if (!wasmtime_trap_code(trap, &code)) fail("not a trap");
      // Where the stack ends depends on the engine.
      puts(code == WASMTIME_TRAP_CODE_STACK_OVERFLOW ? "deep" : code == WASMTIME_TRAP_CODE_MEMORY_OUT_OF_BOUNDS ? "beyond" : "trap");
      return 0;
    }
    uint32_t half;
    uint64_t whole, halves[2];
    if (!given && !thrown) puts("nothing");
    for (size_t i = 0; i < given; i++) {
      switch (results[i].kind) {
        case WASMTIME_I32: printf("i32:%" PRIu32, (uint32_t)results[i].of.i32); break;
        case WASMTIME_I64: printf("i64:%" PRIu64, (uint64_t)results[i].of.i64); break;
        case WASMTIME_F32: memcpy(&half, &results[i].of.f32, 4); printf("f32:%" PRIu32, half); break;
        case WASMTIME_F64: memcpy(&whole, &results[i].of.f64, 8); printf("f64:%" PRIu64, whole); break;
        case WASMTIME_V128: memcpy(halves, &results[i].of.v128, 16); printf("v128:%" PRIu64 ",%" PRIu64, halves[0], halves[1]); break;
        case WASMTIME_FUNCREF: printf("funcref:%s", wasmtime_funcref_is_null(&results[i].of.funcref) ? "null" : "any"); break;
        case WASMTIME_EXNREF: printf("exnref:%s", wasmtime_exnref_is_null(&results[i].of.exnref) ? "null" : "any"); break;
        case WASMTIME_EXTERNREF:
          if (wasmtime_externref_is_null(&results[i].of.externref)) printf("externref:null");
          else if (!wasmtime_externref_data(context, &results[i].of.externref)) printf("externref:any");
          else printf("externref:%" PRIu64, (uint64_t)wasmtime_externref_data(context, &results[i].of.externref) - 1);
          break;
        case WASMTIME_ANYREF: printf("anyref:%s", wasmtime_anyref_is_null(&results[i].of.anyref) ? "null" : "any"); break;
        default: fail("a result of another type");
      }
      putchar(i + 1 < given ? ' ' : '\n');
    }
    uint64_t hash = 14695981039346656037u;
    for (int n = 0; n < hashed; n++) {
      const uint8_t *data = wasmtime_memory_data(context, &memories[n].of.memory);
      for (size_t i = 0, end = wasmtime_memory_data_size(context, &memories[n].of.memory); i < end; i++) hash = (hash ^ data[i]) * 1099511628211u;
    }
    if (hashed) printf("%" PRIu64 "\n", hash);
  }
  return 0;
}
