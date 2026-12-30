// One small loop for each kind of SIMD instruction, to find out which of them an engine translates badly. Together they
// contain every instruction of the fixed-width SIMD extension; a test in the harness checks that.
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
      if (kind == 1) *(float *)to = (float)(int32_t)(s % 200001) / 100.0f - 1000.0f;
      else if (kind == 2) { if (i % 8 == 0) *(double *)to = (double)(int32_t)(s % 200001) / 100.0 - 1000.0; }
      else *(uint32_t *)to = s;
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

LOOP(bitwise, 0, x = wasm_v128_or(wasm_v128_and(x, a), RAW2("v128.andnot", b, x)); x = wasm_v128_xor(x, wasm_v128_not(a)); x = wasm_v128_bitselect(x, a, b))
LOOP(add_int, 0, x = wasm_i8x16_add(x, a); x = wasm_i16x8_add(x, b); x = wasm_i32x4_add(x, a); x = wasm_i64x2_add(x, b); x = wasm_i8x16_sub(x, b);
     x = wasm_i16x8_sub(x, a); x = wasm_i32x4_sub(x, b); x = wasm_i64x2_sub(x, a))
LOOP(mul_small, 0, x = wasm_i16x8_mul(x, a); x = wasm_i32x4_mul(x, b); XOR(a))
LOOP(mul_i64, 0, x = wasm_i64x2_mul(x, a); XOR(b))
LOOP(saturate, 0, x = wasm_i8x16_add_sat(x, a); x = wasm_u8x16_add_sat(x, b); x = wasm_i8x16_sub_sat(x, b); x = wasm_u8x16_sub_sat(x, a);
     x = wasm_i16x8_add_sat(x, a); x = wasm_u16x8_add_sat(x, b); x = wasm_i16x8_sub_sat(x, b); x = wasm_u16x8_sub_sat(x, a); XOR(b))
LOOP(abs_neg, 0, x = wasm_i8x16_abs(x); XOR(a); x = wasm_i16x8_abs(x); XOR(b); x = wasm_i32x4_abs(x); XOR(a); x = wasm_i64x2_abs(x); XOR(b);
     x = wasm_i8x16_neg(x); XOR(a); x = wasm_i16x8_neg(x); XOR(b); x = wasm_i32x4_neg(x); XOR(a); x = wasm_i64x2_neg(x))
LOOP(popcnt, 0, x = wasm_i8x16_add(wasm_i8x16_popcnt(wasm_v128_xor(x, a)), b))
LOOP(avgr, 0, x = wasm_u8x16_avgr(x, a); x = wasm_u16x8_avgr(x, b))
LOOP(minmax_int, 0, x = wasm_i8x16_min(x, a); x = wasm_u8x16_max(x, b); x = wasm_i8x16_max(x, b); x = wasm_u8x16_min(x, a); XOR(b); x = wasm_i16x8_min(x, a);
     x = wasm_u16x8_max(x, b); x = wasm_i16x8_max(x, b); x = wasm_u16x8_min(x, a); XOR(a); x = wasm_i32x4_min(x, a); x = wasm_u32x4_max(x, b);
     x = wasm_i32x4_max(x, b); x = wasm_u32x4_min(x, a); XOR(b))
LOOP(shift, 0, int n = i >> 4; x = wasm_i8x16_shl(x, n); XOR(a); x = wasm_i16x8_shl(x, n); XOR(b); x = wasm_i32x4_shl(x, n); XOR(a); x = wasm_i64x2_shl(x, n); XOR(b);
     x = wasm_i8x16_shr(x, n); XOR(a); x = wasm_i16x8_shr(x, n); XOR(b); x = wasm_i32x4_shr(x, n); XOR(a); x = wasm_i64x2_shr(x, n); XOR(b);
     x = wasm_u8x16_shr(x, n); XOR(a); x = wasm_u16x8_shr(x, n); XOR(b); x = wasm_u32x4_shr(x, n); XOR(a); x = wasm_u64x2_shr(x, n); XOR(b))
LOOP(shift_fixed, 0, XOR(a); x = wasm_v128_or(wasm_i32x4_shl(x, 7), wasm_u32x4_shr(x, 25)); XOR(b); x = wasm_v128_or(wasm_i64x2_shl(x, 13), wasm_u64x2_shr(x, 51));
     x = wasm_i16x8_shr(x, 3); x = wasm_i32x4_shr(x, 5); XOR(a); x = wasm_u8x16_shr(x, 2))
LOOP(compare_small, 0, XOR(wasm_i8x16_eq(x, a)); XOR(wasm_i8x16_ne(a, b)); XOR(wasm_i8x16_lt(x, b)); XOR(wasm_u8x16_lt(x, a)); XOR(wasm_i8x16_gt(x, a)); XOR(wasm_u8x16_gt(x, b));
     XOR(wasm_i8x16_le(x, b)); XOR(wasm_u8x16_le(x, a)); XOR(wasm_i8x16_ge(x, a)); XOR(wasm_u8x16_ge(x, b)); XOR(wasm_i16x8_eq(x, a)); XOR(wasm_i16x8_ne(a, b));
     XOR(wasm_i16x8_lt(x, b)); XOR(wasm_u16x8_lt(x, a)); XOR(wasm_i16x8_gt(x, a)); XOR(wasm_u16x8_gt(x, b)); XOR(wasm_i16x8_le(x, b)); XOR(wasm_u16x8_le(x, a));
     XOR(wasm_i16x8_ge(x, a)); XOR(wasm_u16x8_ge(x, b)))
LOOP(compare_large, 0, XOR(wasm_i32x4_eq(x, a)); XOR(wasm_i32x4_ne(a, b)); XOR(wasm_i32x4_lt(x, b)); XOR(wasm_u32x4_lt(x, a)); XOR(wasm_i32x4_gt(x, a)); XOR(wasm_u32x4_gt(x, b));
     XOR(wasm_i32x4_le(x, b)); XOR(wasm_u32x4_le(x, a)); XOR(wasm_i32x4_ge(x, a)); XOR(wasm_u32x4_ge(x, b)); XOR(wasm_i64x2_eq(x, a)); XOR(wasm_i64x2_ne(a, b));
     XOR(wasm_i64x2_lt(x, b)); XOR(wasm_i64x2_gt(x, a)); XOR(wasm_i64x2_le(x, b)); XOR(wasm_i64x2_ge(x, a)))
LOOP(compare_float, 1, XOR(wasm_f32x4_eq(a, b)); XOR(wasm_f32x4_ne(a, b)); XOR(wasm_f32x4_lt(a, b)); XOR(wasm_f32x4_gt(a, b)); XOR(wasm_f32x4_le(a, b)); XOR(wasm_f32x4_ge(a, b));
     XOR(wasm_f64x2_eq(a, b)); XOR(wasm_f64x2_ne(a, b)); XOR(wasm_f64x2_lt(a, b)); XOR(wasm_f64x2_gt(a, b)); XOR(wasm_f64x2_le(a, b)); XOR(wasm_f64x2_ge(a, b)))
LOOP(masks, 0, uint32_t m = wasm_i8x16_bitmask(wasm_i8x16_eq(a, b)); m += wasm_i16x8_bitmask(a) + wasm_i32x4_bitmask(b) + wasm_i64x2_bitmask(a);
     m += wasm_v128_any_true(wasm_v128_and(a, b)) + wasm_i8x16_all_true(a) + wasm_i16x8_all_true(b) + wasm_i32x4_all_true(a) + wasm_i64x2_all_true(b);
     x = wasm_i32x4_add(x, wasm_i32x4_splat(m)))
LOOP(shuffle, 0, x = wasm_i8x16_shuffle(x, a, 1, 17, 3, 19, 5, 21, 7, 23, 0, 31, 2, 29, 4, 27, 6, 25); x = wasm_i32x4_shuffle(x, b, 1, 4, 3, 6);
     x = wasm_i8x16_shuffle(x, x, 2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13); x = wasm_i8x16_shuffle(x, a, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20);
     x = wasm_i16x8_shuffle(x, b, 0, 8, 1, 9, 2, 10, 3, 11))
LOOP(swizzle, 0, x = wasm_i8x16_swizzle(a, x); XOR(b); x = wasm_i8x16_swizzle(b, wasm_v128_and(x, wasm_i8x16_splat(15))))
LOOP(extend, 0, v128_t y = wasm_i16x8_add(wasm_i16x8_extend_low_i8x16(a), wasm_u16x8_extend_high_u8x16(b)); y = wasm_i16x8_add(y, wasm_u16x8_extend_low_u8x16(b));
     y = wasm_i16x8_add(y, wasm_i16x8_extend_high_i8x16(a)); v128_t z = wasm_i32x4_add(wasm_i32x4_extend_low_i16x8(y), wasm_u32x4_extend_high_u16x8(y));
     z = wasm_i32x4_add(z, wasm_u32x4_extend_low_u16x8(a)); z = wasm_i32x4_add(z, wasm_i32x4_extend_high_i16x8(b));
     v128_t w = wasm_i64x2_add(wasm_i64x2_extend_low_i32x4(z), wasm_u64x2_extend_high_u32x4(z)); w = wasm_i64x2_add(w, wasm_u64x2_extend_low_u32x4(a));
     x = wasm_i64x2_add(x, wasm_i64x2_add(w, wasm_i64x2_extend_high_i32x4(b))))
LOOP(narrow, 0, XOR(wasm_i8x16_narrow_i16x8(a, b)); XOR(wasm_u8x16_narrow_i16x8(b, a)); XOR(wasm_i16x8_narrow_i32x4(a, b)); XOR(wasm_u16x8_narrow_i32x4(b, a)))
LOOP(extmul_small, 0, v128_t y = wasm_i16x8_add(wasm_i16x8_extmul_low_i8x16(a, b), wasm_i16x8_extmul_high_i8x16(a, b)); y = wasm_i16x8_add(y, wasm_u16x8_extmul_low_u8x16(a, b));
     y = wasm_i16x8_add(y, wasm_u16x8_extmul_high_u8x16(a, b)); v128_t z = wasm_i32x4_add(wasm_i32x4_extmul_low_i16x8(y, b), wasm_i32x4_extmul_high_i16x8(y, b));
     z = wasm_i32x4_add(z, wasm_u32x4_extmul_low_u16x8(y, a)); x = wasm_i32x4_add(x, wasm_i32x4_add(z, wasm_u32x4_extmul_high_u16x8(y, a))))
LOOP(extmul_large, 0, v128_t y = wasm_i64x2_add(wasm_i64x2_extmul_low_i32x4(a, b), wasm_i64x2_extmul_high_i32x4(a, b)); y = wasm_i64x2_add(y, wasm_u64x2_extmul_low_u32x4(a, b));
     x = wasm_i64x2_add(x, wasm_i64x2_add(y, wasm_u64x2_extmul_high_u32x4(a, b))))
LOOP(pairwise, 0, v128_t y = wasm_i16x8_add(wasm_i16x8_extadd_pairwise_i8x16(a), wasm_u16x8_extadd_pairwise_u8x16(b));
     x = wasm_i32x4_add(x, wasm_i32x4_add(wasm_i32x4_extadd_pairwise_i16x8(y), wasm_u32x4_extadd_pairwise_u16x8(y))))
LOOP(dot, 0, x = wasm_i32x4_add(x, wasm_i32x4_dot_i16x8(a, b)); x = wasm_i32x4_add(x, wasm_i32x4_dot_i16x8(b, x)))
LOOP(q15mulr, 0, x = wasm_i16x8_q15mulr_sat(x, a); XOR(b))
LOOP(arith_f32, 1, x = wasm_f32x4_div(wasm_f32x4_add(a, wasm_f32x4_mul(b, b)), wasm_f32x4_add(wasm_f32x4_abs(wasm_f32x4_sub(b, a)), wasm_f32x4_splat(1)));
     x = wasm_f32x4_neg(wasm_f32x4_sqrt(wasm_f32x4_abs(x))))
LOOP(arith_f64, 2, x = wasm_f64x2_div(wasm_f64x2_add(a, wasm_f64x2_mul(b, b)), wasm_f64x2_add(wasm_f64x2_abs(wasm_f64x2_sub(b, a)), wasm_f64x2_splat(1)));
     x = wasm_f64x2_neg(wasm_f64x2_sqrt(wasm_f64x2_abs(x))))
LOOP(muladd_f32, 1, x = wasm_f32x4_add(wasm_f32x4_mul(x, wasm_f32x4_splat(0.5f)), wasm_f32x4_mul(a, b)); x = wasm_f32x4_sub(x, a))
LOOP(minmax_f32, 1, x = wasm_f32x4_max(wasm_f32x4_min(a, b), wasm_f32x4_sub(a, b)); x = wasm_f32x4_min(x, a))
LOOP(minmax_f64, 2, x = wasm_f64x2_max(wasm_f64x2_min(a, b), wasm_f64x2_sub(a, b)); x = wasm_f64x2_min(x, a))
LOOP(pminmax, 1, v128_t y = wasm_f32x4_pmax(wasm_f32x4_pmin(a, b), wasm_f32x4_sub(a, b)); v128_t z = wasm_f64x2_pmax(wasm_f64x2_pmin(a, b), wasm_f64x2_sub(a, b)); x = wasm_v128_xor(y, z))
LOOP(round, 1, v128_t y = wasm_f32x4_add(wasm_f32x4_ceil(a), wasm_f32x4_floor(b)); y = wasm_f32x4_add(y, wasm_f32x4_trunc(a)); XOR(wasm_f32x4_add(y, wasm_f32x4_nearest(b)));
     v128_t z = wasm_f64x2_add(wasm_f64x2_ceil(a), wasm_f64x2_floor(b)); z = wasm_f64x2_add(z, wasm_f64x2_trunc(a)); XOR(wasm_f64x2_add(z, wasm_f64x2_nearest(b))))
LOOP(to_float, 0, XOR(wasm_f32x4_convert_i32x4(a)); XOR(wasm_f32x4_convert_u32x4(b)); XOR(wasm_f64x2_convert_low_i32x4(a)); XOR(wasm_f64x2_convert_low_u32x4(b));
     XOR(wasm_f64x2_promote_low_f32x4(wasm_f32x4_convert_i32x4(b))); XOR(wasm_f32x4_demote_f64x2_zero(wasm_f64x2_convert_low_i32x4(b))))
LOOP(to_int, 1, XOR(wasm_i32x4_trunc_sat_f32x4(a)); XOR(wasm_u32x4_trunc_sat_f32x4(b)); XOR(wasm_i32x4_trunc_sat_f64x2_zero(a)); XOR(wasm_u32x4_trunc_sat_f64x2_zero(b)))
LOOP(load_wide, 0, XOR(LOAD("i16x8.load8x8_s", p)); XOR(LOAD("i16x8.load8x8_u", q)); XOR(LOAD("i32x4.load16x4_s", q)); XOR(LOAD("i32x4.load16x4_u", p)); XOR(LOAD("i64x2.load32x2_s", p)); XOR(LOAD("i64x2.load32x2_u", q)))
LOOP(load_one, 0, x = wasm_i8x16_add(x, wasm_v128_load8_splat(p)); XOR(wasm_v128_load16_splat(q + 2)); XOR(wasm_v128_load32_splat(p + 4)); XOR(wasm_v128_load64_splat(q + 8));
     XOR(LOAD("v128.load32_zero", q)); XOR(LOAD("v128.load64_zero", p)); x = RAW2("v128.load8_lane 0, 5", q + 1, x); x = RAW2("v128.load16_lane 0, 3", p + 2, x);
     x = wasm_v128_load32_lane(q + 4, x, 1); x = wasm_v128_load64_lane(p + 8, x, 1))
LOOP(store_lane, 0, XOR(a); wasm_v128_store8_lane(c + 1, x, 3); wasm_v128_store16_lane(c + 2, x, 5); wasm_v128_store32_lane(c + 4, x, 2); wasm_v128_store64_lane(c + 8, x, 0);
     x = wasm_i32x4_add(x, wasm_v128_load(c)))
LOOP(splat, 0, int32_t n = *(int32_t *)p; XOR(wasm_i8x16_splat(n)); XOR(wasm_i16x8_splat(n + 1)); x = wasm_i32x4_add(x, wasm_i32x4_splat(n + 2)); XOR(wasm_i64x2_splat((int64_t)n * 5));
     XOR(wasm_f32x4_splat((float)n)); XOR(wasm_f64x2_splat((double)n)))
LOOP(lanes_int, 0, int32_t n = wasm_i8x16_extract_lane(x, 3) + wasm_u8x16_extract_lane(a, 7) + wasm_i16x8_extract_lane(b, 5) + wasm_u16x8_extract_lane(x, 2) + wasm_i32x4_extract_lane(a, 1);
     int64_t m = wasm_i64x2_extract_lane(b, 1); x = RAW2("i8x16.replace_lane 9", x, n); x = RAW2("i16x8.replace_lane 6", x, n * 3); x = wasm_i32x4_replace_lane(x, 0, n + 7); XOR(a);
     x = wasm_i64x2_replace_lane(x, 1, m + n))
LOOP(lanes_float, 1, float f = wasm_f32x4_extract_lane(a, 1) + wasm_f32x4_extract_lane(b, 2); double d = RAW1("f64x2.extract_lane 1", double, wasm_f64x2_convert_low_i32x4(a));
     x = wasm_f32x4_replace_lane(b, 3, f); XOR(a); x = wasm_f64x2_replace_lane(x, 0, d + 1.0))
