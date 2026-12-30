// The same for relaxed SIMD: a loop for each kind of instruction. With these numbers, each has only one result.
#define RELAXED
#include "loops.h"

LOOP(relaxed_madd_f32, 1, x = wasm_f32x4_relaxed_madd(x, wasm_f32x4_splat(0.5f), a); x = wasm_f32x4_relaxed_nmadd(a, b, x))
LOOP(relaxed_madd_f64, 2, x = wasm_f64x2_relaxed_madd(x, wasm_f64x2_splat(0.5), a); x = wasm_f64x2_relaxed_nmadd(a, b, x))
LOOP(relaxed_minmax_f32, 1, x = wasm_f32x4_relaxed_max(wasm_f32x4_relaxed_min(a, b), wasm_f32x4_sub(a, b)); x = wasm_f32x4_relaxed_min(x, a))
LOOP(relaxed_minmax_f64, 2, x = wasm_f64x2_relaxed_max(wasm_f64x2_relaxed_min(a, b), wasm_f64x2_sub(a, b)); x = wasm_f64x2_relaxed_min(x, a))
LOOP(relaxed_select, 0, x = wasm_i8x16_relaxed_laneselect(x, a, wasm_i8x16_lt(x, b)); x = wasm_i16x8_relaxed_laneselect(x, b, wasm_i16x8_gt(x, a)); XOR(a);
     x = wasm_i32x4_relaxed_laneselect(x, a, wasm_i32x4_lt(x, b)); x = wasm_i64x2_relaxed_laneselect(x, b, wasm_i64x2_gt(x, a)))
LOOP(relaxed_swizzle, 0, XOR(wasm_i8x16_relaxed_swizzle(a, wasm_v128_and(b, wasm_i8x16_splat(15)))))
LOOP(relaxed_to_int, 1, XOR(wasm_i32x4_relaxed_trunc_f32x4(a)); XOR(wasm_u32x4_relaxed_trunc_f32x4(wasm_f32x4_abs(b)));
     XOR(wasm_i32x4_relaxed_trunc_f64x2_zero(wasm_f64x2_promote_low_f32x4(a))); XOR(wasm_u32x4_relaxed_trunc_f64x2_zero(wasm_f64x2_promote_low_f32x4(wasm_f32x4_abs(b)))))
LOOP(relaxed_q15mulr, 0, x = wasm_i16x8_relaxed_q15mulr(x, a); XOR(b))
LOOP(relaxed_dot, 0, XOR(wasm_i16x8_relaxed_dot_i8x16_i7x16(a, b)))
LOOP(relaxed_dot_add, 0, x = wasm_i32x4_relaxed_dot_i8x16_i7x16_add(a, b, x))
