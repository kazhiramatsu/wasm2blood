;; The contents depend on an import, even though this module needs no heap.
(module
  (import "spectest" "global_i32" (global $base i32))
  (table $t 1 i31ref)
  (elem $items i31ref (item (ref.i31 (global.get $base))))
  (func (export "copy") (result i32)
    (table.init $t $items (i32.const 0) (i32.const 0) (i32.const 1))
    (elem.drop $items)
    (elem.drop $items)
    (table.init $t $items (i32.const 0) (i32.const 0) (i32.const 0))
    (i31.get_s (table.get $t (i32.const 0)))))
(assert_return (invoke "copy") (i32.const 666))
(assert_trap (invoke "copy") "out of bounds table access")
