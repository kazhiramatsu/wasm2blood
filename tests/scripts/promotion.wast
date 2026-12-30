;; A conversion to integers immediately after a promotion of the low two lanes.
(module
  (func (export "signed") (param v128) (result v128)
    (i32x4.trunc_sat_f64x2_s_zero (f64x2.promote_low_f32x4 (local.get 0))))
  (func (export "unsigned") (param v128) (result v128)
    (i32x4.trunc_sat_f64x2_u_zero (f64x2.promote_low_f32x4 (local.get 0))))
  (func (export "relaxed") (param v128) (result v128)
    (i32x4.relaxed_trunc_f64x2_s_zero (f64x2.promote_low_f32x4 (local.get 0))))
  (func (export "relaxed unsigned") (param v128) (result v128)
    (i32x4.relaxed_trunc_f64x2_u_zero (f64x2.promote_low_f32x4 (local.get 0)))))

(assert_return (invoke "signed" (v128.const f32x4 -3.75 9.875 7 -8)) (v128.const i32x4 -3 9 0 0))
(assert_return (invoke "signed" (v128.const f32x4 -inf inf 1 2)) (v128.const i32x4 -2147483648 2147483647 0 0))
(assert_return (invoke "signed" (v128.const f32x4 nan:0x1 -nan:0x123 1 2)) (v128.const i32x4 0 0 0 0))
(assert_return (invoke "unsigned" (v128.const f32x4 -1 0x1p32 3 4)) (v128.const i32x4 0 0xffffffff 0 0))
(assert_return (invoke "unsigned" (v128.const f32x4 nan 0x1p31 5 6)) (v128.const i32x4 0 0x80000000 0 0))
(assert_return (invoke "relaxed" (v128.const f32x4 -2.25 0.75 5 6)) (v128.const i32x4 -2 0 0 0))
(assert_return (invoke "relaxed unsigned" (v128.const f32x4 0x1p31 9.25 5 6)) (v128.const i32x4 0x80000000 9 0 0))
