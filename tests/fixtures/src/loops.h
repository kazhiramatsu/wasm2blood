// What simd_ops.c and relaxed_ops.c have in common: loops that each repeat one kind of instruction.
#include <wasm_simd128.h>

#define SIZE 8192
static _Alignas(16) uint8_t A[SIZE], B[SIZE], C[SIZE];

// Small numbers for the loops that need real floating-point values, any bytes for the others.
static __attribute__((noinline)) void fill(int kind) {
  uint32_t s = 0x9e3779b9;
  for (int i = 0; i < SIZE; i += 4) {
    for (int k = 0; k < 2; ++k) {
      s ^= s << 13, s ^= s >> 17, s ^= s << 5;
      uint8_t *to = (k ? B : A) + i;
#ifdef RELAXED
      // Whole numbers, so that their products are exact: some engines round them before the addition, others do not.
      if (kind == 1) *(float *)to = (float)(int32_t)(s % 2001) - 1000.0f;
      else if (kind == 2) { if (i % 8 == 0) *(double *)to = (double)(int32_t)(s % 2001) - 1000.0; }
#else
      if (kind == 1) *(float *)to = (float)(int32_t)(s % 200001) / 100.0f - 1000.0f;
      else if (kind == 2) { if (i % 8 == 0) *(double *)to = (double)(int32_t)(s % 200001) / 100.0 - 1000.0; }
#endif
#ifdef RELAXED
      // Numbers for which relaxed SIMD has one result: none is -32768, and those in B have 7 bits.
      else *(uint32_t *)to = k ? s & 0x7f7f7f7f : s | 0x00010001;
#else
      else *(uint32_t *)to = s;
#endif
    }
  }
}
__attribute__((export_name("output"))) void *output(void) { return C; }

// With 0 rounds, a loop prepares its input. `a` and `b` come from memory, `x` is the last result: so most of the time goes into the instructions themselves.
#define LOOP(NAME, KIND, ...)                                                                                                    \
  __attribute__((export_name(#NAME))) void NAME(int rounds) {                                                                   \
    if (!rounds) fill(KIND);                                                                                                     \
    for (int r = 0; r < rounds; ++r) {                                                                                           \
      v128_t x = wasm_v128_load(C);                                                                                              \
      for (int i = 0; i < SIZE; i += 16) {                                                                                       \
        const uint8_t *p = A + i, *q = B + i;                                                                                    \
        uint8_t *c = C + i;                                                                                                      \
        v128_t a = wasm_v128_load(p), b = wasm_v128_load(q);                                                                     \
        (void)a, (void)b;                                                                                                        \
        __VA_ARGS__;                                                                                                             \
        wasm_v128_store(c, x);                                                                                                   \
      }                                                                                                                          \
    }                                                                                                                            \
  }
// The C compiler would choose other instructions for some of these.
#define RAW1(OP, T, V) ({ T o; __asm__("local.get %1\n" OP "\nlocal.set %0" : "=r"(o) : "r"(V)); o; })
#define RAW2(OP, V, W) ({ v128_t o; __asm__("local.get %1\nlocal.get %2\n" OP "\nlocal.set %0" : "=r"(o) : "r"(V), "r"(W)); o; })
#define LOAD(OP, P) RAW1(OP " 0", v128_t, P)
#define XOR(...) x = wasm_v128_xor(x, __VA_ARGS__)
