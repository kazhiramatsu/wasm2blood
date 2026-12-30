;; The instructions for exceptions that came before `try_table` and that compilers still write: `try`, `catch`, `catch_all`,
;; `rethrow` and `delegate`. V8 gives the same answers.

(module
  (type $to-i32 (func (param i32) (result i32)))
  (tag $a (param i32))
  (tag $b (param i64 f64))
  (tag $none)
  (global $log (mut i32) (i32.const 0))
  (table $calls funcref (elem $odd $kinds))

  (func $note (param i32) (global.set $log (i32.add (i32.mul (global.get $log) (i32.const 10)) (local.get 0))))
  (func (export "log") (result i32) (global.get $log) (global.set $log (i32.const 0)))

  (func $odd (type $to-i32)
    (if (i32.and (local.get 0) (i32.const 1)) (then (throw $a (i32.mul (local.get 0) (i32.const 10)))))
    (i32.add (local.get 0) (i32.const 100)))
  ;; 0 to 2 throw, and others come back.
  (func $kinds (type $to-i32)
    (block (block (block (block (br_table 0 1 2 3 (local.get 0))) (throw $a (i32.const 5))) (throw $b (i64.const 6) (f64.const 0.5))) (throw $none))
    (local.get 0))

  (func $values (export "values") (param i32) (result i32)
    try (result i32)
      local.get 0
      call $odd
    catch $a
      i32.const 1
      i32.add
    end)

  ;; Which `catch` it is, with values of its own and one below.
  (func (export "which") (param i32) (result f64)
    f64.const 1000
    try (result f64)
      local.get 0
      call $kinds
      f64.convert_i32_s
    catch $a
      f64.convert_i32_s
      f64.const 0.25
      f64.add
    catch $b
      f64.const 100
      f64.mul
      call $note-i64
    catch_all
      f64.const -1
    end
    f64.add)
  (func $note-i64 (param i64 f64) (result f64) (call $note (i32.wrap_i64 (local.get 0))) (local.get 1))

  ;; Without a `catch`, it goes on outside.
  (func (export "no-catch") (param i32) (result i32)
    try (result i32)
      try (result i32)
        local.get 0
        call $odd
      end
      i32.const 1000
      i32.add
    catch_all
      i32.const 7
    end)

  ;; Cleans up on the way out, as destructors do.
  (func $cleans (param i32) (result i32)
    try (result i32)
      try (result i32)
        local.get 0
        call $kinds
      catch_all
        i32.const 1
        call $note
        rethrow 0
      end
    catch_all
      i32.const 2
      call $note
      rethrow 0
    end)
  (func (export "cleans") (param i32) (result i32)
    try (result i32)
      local.get 0
      call $cleans
    catch $a
      i32.const 50
      i32.add
    catch $b
      drop
      i32.wrap_i64
      i32.const 60
      i32.add
    end)

  ;; Throws the outer exception again from within the `catch` of the inner one.
  (func (export "rethrow-outer") (param i32) (result i32)
    try (result i32)
      try (result i32)
        local.get 0
        call $odd
      catch $a
        drop
        try (result i32)
          i32.const 1
          call $kinds
        catch $b
          drop
          drop
          local.get 0
          i32.const 5
          i32.lt_s
          if
            rethrow 2
          end
          rethrow 0
        end
      end
    catch $a
      i32.const 1
      i32.add
    catch $b
      drop
      i32.wrap_i64
    end)

  ;; What a `catch` throws, the same `try` does not catch.
  (func (export "catch-throws") (param i32) (result i32)
    try (result i32)
      try (result i32)
        local.get 0
        call $odd
      catch $a
        i32.const 1
        i32.add
        throw $a
      catch_all
        i32.const 0
      end
    catch $a
      i32.const 2
      i32.mul
    end)

  ;; Hands on to the `try` around the next one.
  (func (export "delegate") (param i32) (result i32)
    try $outer (result i32)
      try $middle (result i32)
        try (result i32)
          local.get 0
          call $odd
        delegate $outer
      catch_all
        i32.const -1
      end
    catch_all
      i32.const -2
    end)
  ;; Out of the function, past what is around it.
  (func (export "delegate-out") (param i32) (result i32)
    try (result i32)
      try (result i32)
        local.get 0
        call $odd
      delegate 1
    catch_all
      i32.const -1
    end)
  ;; A label that is no `try`: the next one around it counts.
  (func (export "delegate-block") (param i32) (result i32)
    try (result i32)
      block $l (result i32)
        try (result i32)
          i32.const 1
          drop
          try (result i32)
            local.get 0
            call $odd
          delegate $l
        catch_all
          i32.const -1
        end
      end
    catch_all
      i32.const -2
    end)
  ;; From a `catch`, past its own `try`.
  (func (export "delegate-in-catch") (param i32) (result i32)
    try (result i32)
      try $l (result i32)
        i32.const 3
        call $odd
      catch $a
        drop
        try (result i32)
          local.get 0
          call $odd
        delegate $l
      end
    catch $a
      i32.const 1
      i32.add
    end)

  ;; The value waits while another exception comes and goes.
  (func (export "waits") (param i32) (result i32)
    try (result i32)
      local.get 0
      call $odd
    catch $a
      try (result i32)
        local.get 0
        i32.const 2
        i32.add
        call $odd
      catch $a
        i32.const 1
        i32.add
      end
      i32.sub
    end)

  (func (export "waits-for-call") (param i32) (result i32)
    try (result i32)
      local.get 0
      call $odd
    catch $a
      local.get 0
      i32.const 2
      i32.add
      call $values
      i32.sub
    end)

  (func (export "parameters") (param i32) (result i32) (local $x i32)
    i32.const 5
    local.get 0
    try (param i32 i32) (result i32)
      local.tee $x
      call $odd
      i32.add
    catch $a
      local.get $x
      i32.sub
    end)

  ;; Leaves the `try` and its `catch` by jumps.
  (func (export "jumps") (param i32) (result i32)
    block $out (result i32)
      try $t (result i32)
        local.get 0
        i32.eqz
        if
          i32.const 1
          br $t
        end
        local.get 0
        call $odd
        br $out
      catch $a
        local.get 0
        i32.const 3
        i32.eq
        if
          i32.const 9
          return
        end
        br $t
      end
      i32.const 1000
      i32.add
    end)

  ;; Until nothing is thrown.
  (func (export "retry") (param i32) (result i32)
    loop $again (result i32)
      try (result i32)
        local.get 0
        call $kinds
      catch_all
        local.get 0
        i32.const 1
        i32.add
        local.set 0
        i32.const 1
        call $note
        br $again
      end
    end)

  (func (export "indirect") (param i32 i32) (result i32)
    try (result i32)
      local.get 1
      local.get 0
      call_indirect $calls (type $to-i32)
    catch $a
      i32.const -1
      i32.xor
    catch_all
      i32.const 33
    end)

  (func (export "trap") (param i32) (result i32)
    try (result i32)
      i32.const 1
      local.get 0
      i32.div_u
    catch_all
      i32.const 5
    end)

  ;; Thrown and caught in the same function.
  (func (export "local") (param i32) (result i32)
    try (result i32)
      try
        local.get 0
        if
          i32.const 4
          throw $a
        end
        throw $none
      catch $none
        i32.const 8
        throw $a
      end
      i32.const 0
    catch $a
    end)

  ;; Without anything in it that throws.
  (func (export "quiet") (param i32) (result i32)
    try (result i32)
      local.get 0
      i32.const 1
      i32.add
    catch $a
      i32.const 2
      i32.mul
    catch_all
      i32.const 0
    end)

  (func (export "uncaught") (param i32) (result i32)
    try (result i32)
      local.get 0
      call $kinds
    catch $b
      drop
      drop
      i32.const 0
    end)
)

(assert_return (invoke "values" (i32.const 2)) (i32.const 102))
(assert_return (invoke "values" (i32.const 3)) (i32.const 31))
(assert_return (invoke "which" (i32.const 0)) (f64.const 1005.25))
(assert_return (invoke "which" (i32.const 1)) (f64.const 1050))
(assert_return (invoke "log") (i32.const 6))
(assert_return (invoke "which" (i32.const 2)) (f64.const 999))
(assert_return (invoke "which" (i32.const 3)) (f64.const 1003))
(assert_return (invoke "no-catch" (i32.const 2)) (i32.const 1102))
(assert_return (invoke "no-catch" (i32.const 3)) (i32.const 7))
(assert_return (invoke "log") (i32.const 0))
(assert_return (invoke "cleans" (i32.const 0)) (i32.const 55))
(assert_return (invoke "log") (i32.const 12))
(assert_return (invoke "cleans" (i32.const 1)) (i32.const 66))
(assert_exception (invoke "cleans" (i32.const 2)))
(assert_return (invoke "log") (i32.const 1212))
(assert_return (invoke "cleans" (i32.const 3)) (i32.const 3))
(assert_return (invoke "log") (i32.const 0))
(assert_return (invoke "rethrow-outer" (i32.const 1)) (i32.const 11))
(assert_return (invoke "rethrow-outer" (i32.const 2)) (i32.const 102))
(assert_return (invoke "rethrow-outer" (i32.const 3)) (i32.const 31))
(assert_return (invoke "rethrow-outer" (i32.const -1)) (i32.const -9))
(assert_return (invoke "rethrow-outer" (i32.const 5)) (i32.const 6))
(assert_return (invoke "catch-throws" (i32.const 2)) (i32.const 102))
(assert_return (invoke "catch-throws" (i32.const 3)) (i32.const 62))
(assert_return (invoke "delegate" (i32.const 2)) (i32.const 102))
(assert_return (invoke "delegate" (i32.const 3)) (i32.const -2))
(assert_return (invoke "delegate-out" (i32.const 2)) (i32.const 102))
(assert_exception (invoke "delegate-out" (i32.const 3)))
(assert_return (invoke "delegate-block" (i32.const 2)) (i32.const 102))
(assert_return (invoke "delegate-block" (i32.const 3)) (i32.const -2))
(assert_return (invoke "delegate-in-catch" (i32.const 2)) (i32.const 102))
(assert_return (invoke "delegate-in-catch" (i32.const 5)) (i32.const 51))
(assert_return (invoke "waits" (i32.const 2)) (i32.const 102))
(assert_return (invoke "waits" (i32.const 3)) (i32.const -21))
(assert_return (invoke "waits" (i32.const 5)) (i32.const -21))
(assert_return (invoke "waits-for-call" (i32.const 1)) (i32.const -21))
(assert_return (invoke "waits-for-call" (i32.const 3)) (i32.const -21))
(assert_return (invoke "waits-for-call" (i32.const 5)) (i32.const -21))
(assert_return (invoke "parameters" (i32.const 2)) (i32.const 107))
(assert_return (invoke "parameters" (i32.const 3)) (i32.const 27))
(assert_return (invoke "jumps" (i32.const 0)) (i32.const 1001))
(assert_return (invoke "jumps" (i32.const 1)) (i32.const 1010))
(assert_return (invoke "jumps" (i32.const 2)) (i32.const 102))
(assert_return (invoke "jumps" (i32.const 3)) (i32.const 9))
(assert_return (invoke "retry" (i32.const 0)) (i32.const 3))
(assert_return (invoke "log") (i32.const 111))
(assert_return (invoke "indirect" (i32.const 0) (i32.const 2)) (i32.const 102))
(assert_return (invoke "indirect" (i32.const 0) (i32.const 3)) (i32.const -31))
(assert_return (invoke "indirect" (i32.const 1) (i32.const 1)) (i32.const 33))
(assert_trap (invoke "indirect" (i32.const 2) (i32.const 1)) "undefined element")
(assert_return (invoke "trap" (i32.const 1)) (i32.const 1))
(assert_trap (invoke "trap" (i32.const 0)) "integer divide by zero")
(assert_return (invoke "local" (i32.const 0)) (i32.const 8))
(assert_return (invoke "local" (i32.const 1)) (i32.const 4))
(assert_return (invoke "quiet" (i32.const 1)) (i32.const 2))
(assert_exception (invoke "uncaught" (i32.const 0)))
(assert_return (invoke "uncaught" (i32.const 1)) (i32.const 0))
(assert_exception (invoke "uncaught" (i32.const 2)))
(assert_return (invoke "uncaught" (i32.const 3)) (i32.const 3))

;; A tag that the function does not catch, and results that no `catch` leaves.
(assert_invalid (module (tag) (func try catch 1 end)) "unknown tag")
(assert_invalid (module (tag (param i32)) (func try catch 0 end)) "type mismatch")
(assert_invalid (module (func try (result i32) i32.const 0 catch_all end drop)) "type mismatch")
(assert_invalid (module (func rethrow 0)) "invalid rethrow label")
(assert_invalid (module (func block try catch_all rethrow 1 end end)) "invalid rethrow label")
(assert_invalid (module (func try rethrow 0 catch_all end)) "invalid rethrow label")
