;; Three programs with structures and arrays that are collected, written the way compilers for languages with classes do it. `objects.c`
;; has the same ones. Each leaves its results in the 256 KiB at `output`.

(module
  (memory (export "memory") 5)
  (func (export "_initialize"))
  (func (export "prepare"))
  (func (export "output") (result i32) (i32.const 65536))

  (func $mix (param $x i64) (result i64)
    (local.set $x (i64.mul (i64.xor (local.get $x) (i64.shr_u (local.get $x) (i64.const 30))) (i64.const 0xbf58476d1ce4e5b9)))
    (local.set $x (i64.mul (i64.xor (local.get $x) (i64.shr_u (local.get $x) (i64.const 27))) (i64.const 0x94d049bb133111eb)))
    (i64.xor (local.get $x) (i64.shr_u (local.get $x) (i64.const 31))))
  (func $write (param $at i32) (param $x i64)
    (i64.store (i32.add (i32.const 65536) (i32.shl (local.get $at) (i32.const 3))) (local.get $x)))

  ;; ---- many small objects that live shortly: trees ----

  (type $node (struct (field $left (ref null $node)) (field $right (ref null $node))))
  (func $grow (param $depth i32) (result (ref $node))
    (if (result (ref $node)) (i32.eqz (local.get $depth))
      (then (struct.new $node (ref.null $node) (ref.null $node)))
      (else (struct.new $node
        (call $grow (i32.sub (local.get $depth) (i32.const 1)))
        (call $grow (i32.sub (local.get $depth) (i32.const 1)))))))
  (func $count (param $n (ref $node)) (result i32)
    (local $left (ref null $node))
    (local.set $left (struct.get $node $left (local.get $n)))
    (if (ref.is_null (local.get $left)) (then (return (i32.const 1))))
    (i32.add (i32.const 1) (i32.add
      (call $count (ref.as_non_null (local.get $left)))
      (call $count (ref.as_non_null (struct.get $node $right (local.get $n)))))))

  (func (export "trees")
    (local $long (ref $node)) (local $depth i32) (local $rounds i32) (local $i i32) (local $sum i32) (local $at i32)
    (local.set $long (call $grow (i32.const 14)))
    (local.set $depth (i32.const 4))
    (loop $depths
      (local.set $rounds (i32.shl (i32.const 1) (i32.sub (i32.const 18) (local.get $depth))))
      (local.set $i (i32.const 0))
      (local.set $sum (i32.const 0))
      (loop $again
        (local.set $sum (i32.add (local.get $sum) (call $count (call $grow (local.get $depth)))))
        (br_if $again (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (local.get $rounds))))
      (call $write (local.get $at) (i64.extend_i32_u (local.get $sum)))
      (local.set $at (i32.add (local.get $at) (i32.const 1)))
      (br_if $depths (i32.le_u (local.tee $depth (i32.add (local.get $depth) (i32.const 2))) (i32.const 14))))
    (call $write (local.get $at) (i64.extend_i32_u (call $count (local.get $long)))))

  ;; ---- classes with methods: formulas that are evaluated and made simpler ----

  (rec
    (type $evaluate (func (param (ref $formula) (ref $values)) (result i64)))
    (type $simplify (func (param (ref $formula)) (result (ref $formula))))
    (type $methods (struct (field $evaluate (ref $evaluate)) (field $simplify (ref $simplify))))
    (type $values (array (mut i64)))
    (type $formula (sub (struct (field $class (ref $methods)))))
    (type $constant (sub final $formula (struct (field $class (ref $methods)) (field $value i64))))
    (type $variable (sub final $formula (struct (field $class (ref $methods)) (field $index i32))))
    (type $pair (sub $formula (struct (field $class (ref $methods)) (field $a (ref $formula)) (field $b (ref $formula)))))
    (type $sum (sub final $pair (struct (field $class (ref $methods)) (field $a (ref $formula)) (field $b (ref $formula)))))
    (type $product (sub final $pair (struct (field $class (ref $methods)) (field $a (ref $formula)) (field $b (ref $formula))))))

  (elem declare func $constant_evaluate $variable_evaluate $sum_evaluate $product_evaluate $same $sum_simplify $product_simplify)
  (global $constants (ref $methods) (struct.new $methods (ref.func $constant_evaluate) (ref.func $same)))
  (global $variables (ref $methods) (struct.new $methods (ref.func $variable_evaluate) (ref.func $same)))
  (global $sums (ref $methods) (struct.new $methods (ref.func $sum_evaluate) (ref.func $sum_simplify)))
  (global $products (ref $methods) (struct.new $methods (ref.func $product_evaluate) (ref.func $product_simplify)))

  (func $evaluate (param $f (ref $formula)) (param $values (ref $values)) (result i64)
    (call_ref $evaluate (local.get $f) (local.get $values) (struct.get $methods $evaluate (struct.get $formula $class (local.get $f)))))
  (func $simplify (param $f (ref $formula)) (result (ref $formula))
    (call_ref $simplify (local.get $f) (struct.get $methods $simplify (struct.get $formula $class (local.get $f)))))

  (func $constant_evaluate (type $evaluate) (struct.get $constant $value (ref.cast (ref $constant) (local.get 0))))
  (func $variable_evaluate (type $evaluate)
    (array.get $values (local.get 1) (struct.get $variable $index (ref.cast (ref $variable) (local.get 0)))))
  (func $sum_evaluate (type $evaluate)
    (local $this (ref $sum))
    (local.set $this (ref.cast (ref $sum) (local.get 0)))
    (i64.add
      (call $evaluate (struct.get $sum $a (local.get $this)) (local.get 1))
      (call $evaluate (struct.get $sum $b (local.get $this)) (local.get 1))))
  (func $product_evaluate (type $evaluate)
    (local $this (ref $product))
    (local.set $this (ref.cast (ref $product) (local.get 0)))
    (i64.mul
      (call $evaluate (struct.get $product $a (local.get $this)) (local.get 1))
      (call $evaluate (struct.get $product $b (local.get $this)) (local.get 1))))

  (func $same (type $simplify) (local.get 0))
  (func $new_constant (param $value i64) (result (ref $formula)) (struct.new $constant (global.get $constants) (local.get $value)))
  ;; Whether it is a constant of this value.
  (func $is (param $f (ref $formula)) (param $value i64) (result i32)
    (block $other (result (ref $formula))
      (return (i64.eq (local.get $value)
        (struct.get $constant $value (br_on_cast_fail $other (ref $formula) (ref $constant) (local.get $f))))))
    (drop) (i32.const 0))
  (func $sum_simplify (type $simplify)
    (local $this (ref $sum)) (local $a (ref $formula)) (local $b (ref $formula))
    (local.set $this (ref.cast (ref $sum) (local.get 0)))
    (local.set $a (call $simplify (struct.get $sum $a (local.get $this))))
    (local.set $b (call $simplify (struct.get $sum $b (local.get $this))))
    (if (i32.and (ref.test (ref $constant) (local.get $a)) (ref.test (ref $constant) (local.get $b))) (then
      (return (call $new_constant (i64.add
        (struct.get $constant $value (ref.cast (ref $constant) (local.get $a)))
        (struct.get $constant $value (ref.cast (ref $constant) (local.get $b))))))))
    (if (call $is (local.get $a) (i64.const 0)) (then (return (local.get $b))))
    (if (call $is (local.get $b) (i64.const 0)) (then (return (local.get $a))))
    (struct.new $sum (global.get $sums) (local.get $a) (local.get $b)))
  (func $product_simplify (type $simplify)
    (local $this (ref $product)) (local $a (ref $formula)) (local $b (ref $formula))
    (local.set $this (ref.cast (ref $product) (local.get 0)))
    (local.set $a (call $simplify (struct.get $product $a (local.get $this))))
    (local.set $b (call $simplify (struct.get $product $b (local.get $this))))
    (if (i32.and (ref.test (ref $constant) (local.get $a)) (ref.test (ref $constant) (local.get $b))) (then
      (return (call $new_constant (i64.mul
        (struct.get $constant $value (ref.cast (ref $constant) (local.get $a)))
        (struct.get $constant $value (ref.cast (ref $constant) (local.get $b))))))))
    (if (i32.or (call $is (local.get $a) (i64.const 0)) (call $is (local.get $b) (i64.const 0))) (then (return (call $new_constant (i64.const 0)))))
    (if (call $is (local.get $a) (i64.const 1)) (then (return (local.get $b))))
    (if (call $is (local.get $b) (i64.const 1)) (then (return (local.get $a))))
    (struct.new $product (global.get $products) (local.get $a) (local.get $b)))

  (func $make (param $seed i64) (param $depth i32) (result (ref $formula))
    (local $r i64) (local $a (ref $formula)) (local $b (ref $formula))
    (local.set $r (call $mix (local.get $seed)))
    (if (i32.or (i32.eqz (local.get $depth)) (i64.eqz (i64.and (local.get $r) (i64.const 7)))) (then
      (if (i64.eqz (i64.and (local.get $r) (i64.const 24))) (then
        (return (struct.new $variable (global.get $variables) (i32.wrap_i64 (i64.and (i64.shr_u (local.get $r) (i64.const 8)) (i64.const 15)))))))
      (return (call $new_constant (i64.and (i64.shr_u (local.get $r) (i64.const 8)) (i64.const 3))))))
    (local.set $a (call $make (i64.add (i64.mul (local.get $seed) (i64.const 2)) (i64.const 1)) (i32.sub (local.get $depth) (i32.const 1))))
    (local.set $b (call $make (i64.add (i64.mul (local.get $seed) (i64.const 2)) (i64.const 2)) (i32.sub (local.get $depth) (i32.const 1))))
    (if (i64.eqz (i64.and (local.get $r) (i64.const 32))) (then (return (struct.new $sum (global.get $sums) (local.get $a) (local.get $b)))))
    (struct.new $product (global.get $products) (local.get $a) (local.get $b)))

  (func (export "formulas")
    (local $n i32) (local $i i32) (local $f (ref $formula)) (local $g (ref $formula)) (local $values (ref $values)) (local $x i64)
    (local.set $values (array.new_default $values (i32.const 16)))
    (loop $formulas
      (local.set $f (call $make (i64.extend_i32_u (i32.add (local.get $n) (i32.const 1))) (i32.const 12)))
      (local.set $g (call $simplify (local.get $f)))
      (local.set $x (i64.const 0))
      (local.set $i (i32.const 0))
      (loop $again
        (array.set $values (local.get $values) (i32.and (local.get $i) (i32.const 15)) (call $mix (i64.extend_i32_u (i32.add (local.get $i) (local.get $n)))))
        (local.set $x (i64.add (i64.mul (local.get $x) (i64.const 31)) (i64.sub
          (call $evaluate (local.get $f) (local.get $values))
          (i64.mul (call $evaluate (local.get $g) (local.get $values)) (i64.const 3)))))
        (br_if $again (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 24))))
      (call $write (local.get $n) (local.get $x))
      (br_if $formulas (i32.lt_u (local.tee $n (i32.add (local.get $n) (i32.const 1))) (i32.const 64)))))

  ;; ---- strings and a table that finds them: how often each word comes ----

  (type $string (array (mut i16)))
  (type $entry (struct (field $key (ref $string)) (field $hash i32) (field $uses (mut i32)) (field $next (mut (ref null $entry)))))
  (type $entries (array (mut (ref null $entry))))
  (type $table (struct (field $entries (mut (ref $entries))) (field $size (mut i32))))

  ;; A word of 2 to 9 letters.
  (func $word (param $number i64) (result (ref $string))
    (local $r i64) (local $s (ref $string)) (local $i i32) (local $length i32)
    (local.set $r (call $mix (local.get $number)))
    (local.set $length (i32.add (i32.const 2) (i32.wrap_i64 (i64.and (local.get $r) (i64.const 7)))))
    (local.set $s (array.new_default $string (local.get $length)))
    (loop $letters
      (local.set $r (i64.shr_u (local.get $r) (i64.const 5)))
      (array.set $string (local.get $s) (local.get $i) (i32.add (i32.const 97) (i32.rem_u (i32.wrap_i64 (local.get $r)) (i32.const 26))))
      (br_if $letters (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (local.get $length))))
    (local.get $s))
  (func $hash (param $s (ref $string)) (result i32)
    (local $i i32) (local $h i32)
    (loop $letters
      (local.set $h (i32.add (i32.mul (local.get $h) (i32.const 31)) (array.get_u $string (local.get $s) (local.get $i))))
      (br_if $letters (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (array.len (local.get $s)))))
    (i32.xor (local.get $h) (i32.shr_u (local.get $h) (i32.const 16))))
  (func $equal (param $a (ref $string)) (param $b (ref $string)) (result i32)
    (local $i i32)
    (if (i32.ne (array.len (local.get $a)) (array.len (local.get $b))) (then (return (i32.const 0))))
    (loop $letters
      (if (i32.ne (array.get_u $string (local.get $a) (local.get $i)) (array.get_u $string (local.get $b) (local.get $i))) (then (return (i32.const 0))))
      (br_if $letters (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (array.len (local.get $a)))))
    (i32.const 1))

  (func $widen (param $t (ref $table))
    (local $old (ref $entries)) (local $new (ref $entries)) (local $e (ref null $entry)) (local $next (ref null $entry)) (local $i i32) (local $at i32)
    (local.set $old (struct.get $table $entries (local.get $t)))
    (local.set $new (array.new_default $entries (i32.shl (array.len (local.get $old)) (i32.const 1))))
    (loop $all
      (local.set $e (array.get $entries (local.get $old) (local.get $i)))
      (block $done
        (loop $chain
          (br_if $done (ref.is_null (local.get $e)))
          (local.set $next (struct.get $entry $next (local.get $e)))
          (local.set $at (i32.and (struct.get $entry $hash (local.get $e)) (i32.sub (array.len (local.get $new)) (i32.const 1))))
          (struct.set $entry $next (local.get $e) (array.get $entries (local.get $new) (local.get $at)))
          (array.set $entries (local.get $new) (local.get $at) (local.get $e))
          (local.set $e (local.get $next))
          (br $chain)))
      (br_if $all (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (array.len (local.get $old)))))
    (struct.set $table $entries (local.get $t) (local.get $new)))
  (func $use (param $t (ref $table)) (param $key (ref $string))
    (local $hash i32) (local $at i32) (local $e (ref null $entry))
    (local.set $hash (call $hash (local.get $key)))
    (local.set $at (i32.and (local.get $hash) (i32.sub (array.len (struct.get $table $entries (local.get $t))) (i32.const 1))))
    (local.set $e (array.get $entries (struct.get $table $entries (local.get $t)) (local.get $at)))
    (block $none
      (loop $chain
        (br_if $none (ref.is_null (local.get $e)))
        (if (i32.eq (struct.get $entry $hash (local.get $e)) (local.get $hash)) (then
          (if (call $equal (struct.get $entry $key (local.get $e)) (local.get $key)) (then
            (struct.set $entry $uses (local.get $e) (i32.add (struct.get $entry $uses (local.get $e)) (i32.const 1)))
            (return)))))
        (local.set $e (struct.get $entry $next (local.get $e)))
        (br $chain)))
    (array.set $entries (struct.get $table $entries (local.get $t)) (local.get $at)
      (struct.new $entry (local.get $key) (local.get $hash) (i32.const 1) (array.get $entries (struct.get $table $entries (local.get $t)) (local.get $at))))
    (struct.set $table $size (local.get $t) (i32.add (struct.get $table $size (local.get $t)) (i32.const 1)))
    (if (i32.gt_u (i32.mul (struct.get $table $size (local.get $t)) (i32.const 4))
          (i32.mul (array.len (struct.get $table $entries (local.get $t))) (i32.const 3)))
      (then (call $widen (local.get $t)))))

  (func (export "words")
    (local $t (ref $table)) (local $i i32) (local $r i64) (local $e (ref null $entry)) (local $at i32)
    (local.set $t (struct.new $table (array.new_default $entries (i32.const 16)) (i32.const 0)))
    (loop $text
      (local.set $r (call $mix (i64.extend_i32_u (local.get $i))))
      ;; Few words are common and many are rare.
      (call $use (local.get $t) (call $word (i64.shr_u (i64.and (local.get $r) (i64.const 0x7fff)) (i64.and (i64.shr_u (local.get $r) (i64.const 20)) (i64.const 7)))))
      (br_if $text (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 400000))))
    (call $write (i32.const 32767) (i64.extend_i32_u (struct.get $table $size (local.get $t))))
    (memory.fill (i32.const 65536) (i32.const 0) (i32.const 131072))
    (local.set $i (i32.const 0))
    (loop $all
      (local.set $e (array.get $entries (struct.get $table $entries (local.get $t)) (local.get $i)))
      (local.set $r (i64.const 0))
      (block $done
        (loop $chain
          (br_if $done (ref.is_null (local.get $e)))
          (local.set $r (i64.add (local.get $r) (i64.mul (i64.extend_i32_u (struct.get $entry $hash (local.get $e))) (i64.extend_i32_u (struct.get $entry $uses (local.get $e))))))
          (local.set $e (struct.get $entry $next (local.get $e)))
          (br $chain)))
      (local.set $at (i32.and (local.get $i) (i32.const 16383)))
      (call $write (local.get $at) (i64.add (local.get $r)
        (i64.mul (i64.const 31) (i64.load (i32.add (i32.const 65536) (i32.shl (local.get $at) (i32.const 3)))))))
      (br_if $all (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (array.len (struct.get $table $entries (local.get $t)))))))
)
