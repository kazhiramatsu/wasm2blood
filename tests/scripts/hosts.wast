;; Constructing a host reference can collect one prepared for an earlier argument.
(module
  (func (export "arguments") (param anyref i32 anyref anyref) (result externref i32 externref externref)
    (extern.convert_any (local.get 0))
    (local.get 1)
    (extern.convert_any (local.get 2))
    (extern.convert_any (local.get 3))))
(assert_return (invoke "arguments" (ref.host 0) (i32.const 42) (ref.host 7) (ref.host 0))
  (ref.extern 0) (i32.const 42) (ref.extern 7) (ref.extern 0))
