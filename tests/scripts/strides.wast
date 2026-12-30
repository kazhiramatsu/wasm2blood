;; The first update wraps and all the following ones land on the limit.
(module
  (func (export "exact") (result i32) (local $i i32) (local $count i32)
    (local.set $i (i32.const -16))
    (loop $again
      (local.set $count (i32.add (local.get $count) (i32.const 1)))
      (local.set $i (i32.add (local.get $i) (i32.const 32)))
      (br_if $again (i32.lt_u (local.get $i) (i32.const 8176))))
    local.get $count)
  ;; The bound is crossed after two updates. Equality takes seven.
  (func (export "overshoot") (result i32) (local $i i32)
    (local.set $i (i32.const 0))
    (loop $again
      (local.set $i (i32.add (local.get $i) (i32.const 0x60000000)))
      (br_if $again (i32.lt_u (local.get $i) (i32.const 0xa0000000))))
    local.get $i)
  ;; Looking only at the last update would miss the first one.
  (func (export "two steps") (result i32) (local $i i32)
    (local.set $i (i32.const 0))
    (loop $again
      (local.set $i (i32.add (local.get $i) (i32.const 0x40000000)))
      (local.set $i (i32.add (local.get $i) (i32.const 0x20000000)))
      (br_if $again (i32.lt_u (local.get $i) (i32.const 0xa0000000))))
    local.get $i)
  ;; The second entry to the inner loop starts at the limit.
  (func (export "second entry") (result i32) (local $i i32) (local $pass i32)
    (local.set $i (i32.const 0))
    (loop $outer
      (loop $inner
        (local.set $i (i32.add (local.get $i) (i32.const 0x40000000)))
        (br_if $inner (i32.lt_u (local.get $i) (i32.const 0x80000000))))
      (br_if $outer (i32.lt_u (local.tee $pass (i32.add (local.get $pass) (i32.const 1))) (i32.const 2))))
    local.get $i)
  ;; The first value tested is past the bound even though the difference
  ;; would be a multiple of the step if computed with wrapping arithmetic.
  (func (export "already past") (result i32) (local $i i32)
    (local.set $i (i32.const 0x60000000))
    (loop $again
      (local.set $i (i32.add (local.get $i) (i32.const 0x20000000)))
      (br_if $again (i32.lt_u (local.get $i) (i32.const 0x40000000))))
    local.get $i)
  (func (export "zero step") (result i32) (local $i i32)
    (local.set $i (i32.const 7))
    (loop $again
      (local.set $i (i32.add (local.get $i) (i32.const 0)))
      (br_if $again (i32.lt_u (local.get $i) (i32.const 7))))
    local.get $i))
(assert_return (invoke "exact") (i32.const 256))
(assert_return (invoke "overshoot") (i32.const 0xc0000000))
(assert_return (invoke "two steps") (i32.const 0xc0000000))
(assert_return (invoke "second entry") (i32.const 0xc0000000))
(assert_return (invoke "already past") (i32.const 0x80000000))
(assert_return (invoke "zero step") (i32.const 7))
