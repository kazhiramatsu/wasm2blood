;; Loops that are left at their end, with something to do after them, alone and in each other.
(module
  ;; Counts down, then adds 100.
  (func $once (export "once") (param $n i32) (result i32) (local $s i32)
    (loop $l
      (local.set $s (i32.add (local.get $s) (local.get $n)))
      (br_if $l (local.tee $n (i32.sub (local.get $n) (i32.const 1)))))
    (i32.add (local.get $s) (i32.const 100)))
  ;; An inner loop, and after it the rest of the outer one.
  (func $twice (export "twice") (param $n i32) (result i32) (local $s i32) (local $k i32)
    (loop $o
      (local.set $k (local.get $n))
      (loop $i
        (local.set $s (i32.add (local.get $s) (i32.const 1)))
        (br_if $i (local.tee $k (i32.sub (local.get $k) (i32.const 1)))))
      (local.set $s (i32.mul (local.get $s) (i32.const 3)))
      (br_if $o (local.tee $n (i32.sub (local.get $n) (i32.const 1)))))
    (i32.add (local.get $s) (i32.const 7)))
  ;; Two loops one after the other, each in a condition.
  (func (export "both") (param $n i32) (param $which i32) (result i32) (local $s i32)
    (if (i32.and (local.get $which) (i32.const 1)) (then
      (loop $a
        (local.set $s (i32.add (local.get $s) (i32.const 2)))
        (br_if $a (i32.lt_u (local.get $s) (local.get $n))))
      (local.set $s (i32.xor (local.get $s) (i32.const 64)))))
    (if (i32.and (local.get $which) (i32.const 2)) (then
      (loop $b
        (local.set $s (i32.add (local.get $s) (i32.const 5)))
        (br_if $b (i32.rem_u (local.get $s) (i32.const 7))))
      (local.set $s (i32.add (local.get $s) (i32.const 1000)))))
    (local.get $s))
  ;; The inner loop is left at its end or by a jump out of both.
  (func (export "out") (param $n i32) (param $stop i32) (result i32) (local $s i32) (local $k i32)
    (block $done
      (loop $o
        (local.set $k (i32.const 3))
        (loop $i
          (local.set $s (i32.add (local.get $s) (i32.const 1)))
          (br_if $done (i32.eq (local.get $s) (local.get $stop)))
          (br_if $i (local.tee $k (i32.sub (local.get $k) (i32.const 1)))))
        (local.set $s (i32.add (local.get $s) (i32.const 10)))
        (br_if $o (local.tee $n (i32.sub (local.get $n) (i32.const 1)))))
      (return (i32.add (local.get $s) (i32.const 5000))))
    (i32.add (local.get $s) (i32.const 9000)))
  ;; Loops in the arms of a table of jumps.
  (func (export "arms") (param $n i32) (param $which i32) (result i32) (local $s i32)
    (block $end
      (block $two
        (block $one
          (br_table $one $two $end (local.get $which)))
        (loop $a
          (local.set $s (i32.add (local.get $s) (local.get $n)))
          (br_if $a (local.tee $n (i32.sub (local.get $n) (i32.const 1)))))
        (local.set $s (i32.add (local.get $s) (i32.const 300))))
      (loop $b
        (local.set $s (i32.add (local.get $s) (i32.const 9)))
        (br_if $b (i32.and (local.get $s) (i32.const 3))))
      (local.set $s (i32.sub (local.get $s) (i32.const 1))))
    (i32.add (local.get $s) (i32.const 20000)))
  ;; A loop is all that an arm has, so the code goes on after both arms.
  (func (export "either") (param $n i32) (param $which i32) (result i32) (local $s i32)
    (if (local.get $which)
      (then
        (loop $a
          (local.set $s (i32.add (local.get $s) (local.get $n)))
          (br_if $a (local.tee $n (i32.sub (local.get $n) (i32.const 1))))))
      (else (local.set $s (i32.add (local.get $s) (i32.const 1000)))))
    (i32.add (local.get $s) (i32.const 20000)))
  (func (export "neither") (param $n i32) (param $which i32) (result i32) (local $s i32)
    (loop $o
      (if (i32.and (local.get $n) (i32.const 1))
        (then
          (if (local.get $which)
            (then (loop $a (br_if $a (i32.and (local.tee $s (i32.add (local.get $s) (i32.const 3))) (i32.const 7)))))
            (else (local.set $s (i32.add (local.get $s) (i32.const 100))))))
        (else (loop $b (br_if $b (i32.rem_u (local.tee $s (i32.add (local.get $s) (i32.const 1))) (i32.const 5))))))
      (local.set $s (i32.xor (local.get $s) (i32.const 512)))
      (br_if $o (local.tee $n (i32.sub (local.get $n) (i32.const 1)))))
    (local.get $s))
)
(assert_return (invoke "once" (i32.const 1)) (i32.const 101))
(assert_return (invoke "once" (i32.const 2)) (i32.const 103))
(assert_return (invoke "once" (i32.const 5)) (i32.const 115))
(assert_return (invoke "once" (i32.const 9)) (i32.const 145))
(assert_return (invoke "twice" (i32.const 1)) (i32.const 10))
(assert_return (invoke "twice" (i32.const 2)) (i32.const 28))
(assert_return (invoke "twice" (i32.const 4)) (i32.const 433))
(assert_return (invoke "both" (i32.const 9) (i32.const 0)) (i32.const 0))
(assert_return (invoke "both" (i32.const 9) (i32.const 1)) (i32.const 74))
(assert_return (invoke "both" (i32.const 9) (i32.const 2)) (i32.const 1035))
(assert_return (invoke "both" (i32.const 30) (i32.const 3)) (i32.const 1119))
(assert_return (invoke "both" (i32.const 1) (i32.const 3)) (i32.const 1091))
(assert_return (invoke "out" (i32.const 1) (i32.const 0)) (i32.const 5013))
(assert_return (invoke "out" (i32.const 2) (i32.const 2)) (i32.const 9002))
(assert_return (invoke "out" (i32.const 3) (i32.const 15)) (i32.const 9015))
(assert_return (invoke "out" (i32.const 4) (i32.const 99)) (i32.const 5052))
(assert_return (invoke "arms" (i32.const 3) (i32.const 0)) (i32.const 20323))
(assert_return (invoke "arms" (i32.const 1) (i32.const 0)) (i32.const 20327))
(assert_return (invoke "arms" (i32.const 1) (i32.const 1)) (i32.const 20035))
(assert_return (invoke "arms" (i32.const 5) (i32.const 1)) (i32.const 20035))
(assert_return (invoke "arms" (i32.const 1) (i32.const 2)) (i32.const 20000))
(assert_return (invoke "arms" (i32.const 1) (i32.const 77)) (i32.const 20000))
(assert_return (invoke "either" (i32.const 1) (i32.const 0)) (i32.const 21000))
(assert_return (invoke "either" (i32.const 1) (i32.const 1)) (i32.const 20001))
(assert_return (invoke "either" (i32.const 2) (i32.const 1)) (i32.const 20003))
(assert_return (invoke "either" (i32.const 3) (i32.const 0)) (i32.const 21000))
(assert_return (invoke "either" (i32.const 3) (i32.const 1)) (i32.const 20006))
(assert_return (invoke "either" (i32.const 4) (i32.const 1)) (i32.const 20010))
(assert_return (invoke "either" (i32.const 7) (i32.const 1)) (i32.const 20028))
(assert_return (invoke "either" (i32.const 8) (i32.const 1)) (i32.const 20036))
(assert_return (invoke "either" (i32.const 9) (i32.const 1)) (i32.const 20045))
(assert_return (invoke "either" (i32.const 12) (i32.const 1)) (i32.const 20078))
(assert_return (invoke "neither" (i32.const 1) (i32.const 0)) (i32.const 612))
(assert_return (invoke "neither" (i32.const 1) (i32.const 1)) (i32.const 536))
(assert_return (invoke "neither" (i32.const 2) (i32.const 1)) (i32.const 8))
(assert_return (invoke "neither" (i32.const 3) (i32.const 0)) (i32.const 715))
(assert_return (invoke "neither" (i32.const 3) (i32.const 1)) (i32.const 552))
(assert_return (invoke "neither" (i32.const 4) (i32.const 1)) (i32.const 16))
(assert_return (invoke "neither" (i32.const 7) (i32.const 1)) (i32.const 592))
(assert_return (invoke "neither" (i32.const 8) (i32.const 1)) (i32.const 56))
(assert_return (invoke "neither" (i32.const 9) (i32.const 1)) (i32.const 616))
(assert_return (invoke "neither" (i32.const 12) (i32.const 1)) (i32.const 96))

;; Accumulate both halves of a signed byte dot product. The first pair sums
;; to 32768 before the halves are added. The first two accumulators wrap.
(module
  (func (export "dot8") (param $a v128) (param $b v128) (param $sum v128) (param $n i32) (result v128)
    (loop $again
      (local.set $sum (i32x4.add (local.get $sum)
        (i32x4.dot_i16x8_s (i16x8.extend_low_i8x16_s (local.get $a)) (i16x8.extend_low_i8x16_s (local.get $b)))))
      (local.set $sum (i32x4.add (local.get $sum)
        (i32x4.dot_i16x8_s (i16x8.extend_high_i8x16_s (local.get $a)) (i16x8.extend_high_i8x16_s (local.get $b)))))
      (br_if $again (local.tee $n (i32.sub (local.get $n) (i32.const 1)))))
    (local.get $sum)))
(assert_return (invoke "dot8"
  (v128.const i8x16 -128 -128 -128 127 2 3 4 -5 -128 -128 127 -128 6 7 8 -9)
  (v128.const i8x16 -128 -128 127 -128 -2 3 1 3 -128 -128 -128 127 -1 5 4 -7)
  (v128.const i32x4 2147483647 -2147483648 7 -7) (i32.const 2))
  (v128.const i32x4 -2147352577 2147353600 75 161))
