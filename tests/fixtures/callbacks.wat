;; Calls methods of objects that the host implements, in the way of libraries that wasmify has wrapped.
(module
  (import "wasmify" "callback_invoke" (func $invoke (param i32 i32 i32 i32) (result i64)))
  (memory (export "memory") 1)
  (data (i32.const 16) "request")
  (type $ask (func (param i32 i32) (result i64)))
  (table 1 funcref) (elem (i32.const 0) $ask)
  (global $top (mut i32) (i32.const 1024))
  ;; no memory for more than 1000 bytes at once
  (func $alloc (export "wasm_alloc") (param i32) (result i32) (local i32)
    (if (i32.gt_u (local.get 0) (i32.const 1000)) (then (return (i32.const 0))))
    (local.set 1 (global.get $top))
    (global.set $top (i32.add (global.get $top) (local.get 0)))
    (local.get 1))
  (func (export "used") (result i32) (i32.sub (global.get $top) (i32.const 1024)))
  (func $ask (type $ask) (call $invoke (local.get 0) (local.get 1) (i32.const 16) (i32.const 7)))
  ;; gives the place of the answer * 2^32 + its length
  (func (export "ask") (param i32 i32) (result i64) (call_indirect (type $ask) (local.get 0) (local.get 1) (i32.const 0)))
  (func (export "outside") (result i64) (call $invoke (i32.const 0) (i32.const 0) (i32.const 65530) (i32.const 7))))
