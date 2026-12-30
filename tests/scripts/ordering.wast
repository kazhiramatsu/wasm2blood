;; Values that must be read before another operation overwrites their source.
(module
  (memory 1)
  (data (i32.const 0) "0123456789abcdefghijklmnopqrstuvwxyz")
  (data $first "left")
  (data $next "right")
  (func (export "before store") (result i32)
    i32.const 0 i32.load8_u
    (i32.store8 (i32.const 0) (i32.const 97)))
  (func (export "before copy") (result i32)
    i32.const 1 i32.load8_u
    (memory.copy (i32.const 1) (i32.const 0) (i32.const 1)))
  (func (export "second segment") (result i32)
    (memory.init $first (i32.const 80) (i32.const 0) (i32.const 4))
    (memory.init $next (i32.const 84) (i32.const 0) (i32.const 5))
    (i32.load8_u (i32.const 84)))
  ;; Each overlapping copy starts with a fresh copy of the same alphabet.
  (func (export "move") (param $d i32) (param $s i32) (param $n i32) (param $at i32) (result i32)
    (memory.copy (i32.const 128) (i32.const 0) (i32.const 36))
    (memory.copy (i32.add (i32.const 128) (local.get $d)) (i32.add (i32.const 128) (local.get $s)) (local.get $n))
    (i32.load8_u offset=128 (local.get $at)))
  (func (export "sixteen") (result i32)
    (memory.copy (i32.const 8) (i32.const 0) (i32.const 16))
    (i32.load8_u (i32.const 16))))
;; Move the destination back by one byte or forward by a whole block.
(assert_return (invoke "move" (i32.const 0) (i32.const 1) (i32.const 17) (i32.const 1)) (i32.const 50))
(assert_return (invoke "move" (i32.const 16) (i32.const 0) (i32.const 33) (i32.const 32)) (i32.const 103))
(assert_return (invoke "sixteen") (i32.const 56))
(assert_return (invoke "before store") (i32.const 48))
(assert_return (invoke "before copy") (i32.const 49))
(assert_return (invoke "second segment") (i32.const 114))

(module
  (table 3 4 funcref)
  (func $f)
  (elem declare func $f)
  (func (export "old size") (result i32)
    table.size 0
    (drop (table.grow 0 (ref.null func) (i32.const 1))))
  (func (export "old entry") (result i32)
    (table.set 0 (i32.const 0) (ref.func $f))
    (table.copy 0 0 (i32.const 1) (i32.const 0) (i32.const 2))
    (ref.is_null (table.get 0 (i32.const 2)))))
(assert_return (invoke "old size") (i32.const 3))
(assert_return (invoke "old entry") (i32.const 1))

;; Several values cross a branch or enter an arm of an if or a loop.
(module
  (func (export "slide") (result i32)
    (block $done (result i32 i32)
      i32.const 99 i32.const 23 i32.const 5 br $done)
    i32.sub)
  (func (export "choose") (param i32) (result i32)
    i32.const 23 i32.const 5 local.get 0
    if (param i32 i32) (result i32) i32.add else i32.sub end)
  (func (export "repeat") (result i32) (local $n i32)
    i32.const 7
    loop $again (param i32) (result i32)
      i32.const 2 i32.add
      (br_if $again (i32.lt_u (local.tee $n (i32.add (local.get $n) (i32.const 1))) (i32.const 3)))
    end)
  ;; Branch on a byte after subtracting the start of a range.
  (func (export "range") (param i32) (result i32)
    (block $outside
      (block $inside
        (br_table 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0
                  0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0
                  0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0
                  0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 $outside
                  (i32.sub (i32.and (local.get 0) (i32.const 255)) (i32.const 48))))
      (return (i32.const 1)))
    i32.const 0))
(assert_return (invoke "slide") (i32.const 18))
(assert_return (invoke "choose" (i32.const 0)) (i32.const 18))
(assert_return (invoke "choose" (i32.const 1)) (i32.const 28))
(assert_return (invoke "repeat") (i32.const 13))
(assert_return (invoke "range" (i32.const 47)) (i32.const 0))
(assert_return (invoke "range" (i32.const 48)) (i32.const 1))
(assert_return (invoke "range" (i32.const 367)) (i32.const 1))
(assert_return (invoke "range" (i32.const 112)) (i32.const 0))

;; Negate after conversion to float, and compare numbers of opposite signs.
(module
  (func (export "negate") (result f32) (f32.neg (f32.convert_i32_u (i32.const 1))))
  (func (export "smaller") (param f64 f64) (result f64) (f64.min (local.get 0) (local.get 1))))
(assert_return (invoke "negate") (f32.const -1))
(assert_return (invoke "smaller" (f64.const 3.5) (f64.const -2.5)) (f64.const -2.5))
