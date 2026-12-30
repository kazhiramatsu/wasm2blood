;; The inner block ends with an unconditional branch out of the outer one.
;; A call in the dead suffix takes a vector from memory and returns an i64.
(module
  (memory 1)
  (func $low (param v128) (result i64) (i64x2.extract_lane 0 (local.get 0)))
  (func (export "leave") (param v128) (result i64)
    (block $out
      (block (br $out))
      (return (call $low (v128.load64_zero (i32.const 0)))))
    (call $low (local.get 0)))
  ;; A branch to the inner label can still reach the load.
  (func (export "resume") (param i32) (result i64)
    (block $out
      (block $inner
        (br_if $inner (local.get 0))
        (br $out))
      (return (call $low (v128.load64_zero (i32.const 0)))))
    (i64.const 7)))
(assert_return (invoke "leave" (v128.const i64x2 42 99)) (i64.const 42))
(assert_return (invoke "resume" (i32.const 0)) (i64.const 7))
(assert_return (invoke "resume" (i32.const 1)) (i64.const 0))
