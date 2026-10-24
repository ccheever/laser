import Laser
open Laser

private def expect (name : String) (b : Bool) : IO Unit :=
  unless b do throw (IO.userError s!"semantic regression: {name}")

private def isTrap (t : Trap) (r : Except Outcome Value) : Bool :=
  match r with | .error (.trap u) => t == u | _ => false

private def isInt (n : Int) (r : Except Outcome Value) : Bool :=
  match r with | .ok (.int _ m) => n == m | _ => false

def main : IO Unit := do
  expect "i53 overflow" (isTrap .overflow (checked .i53 (2^53)))
  expect "size underflow" (isTrap .overflow (checked .size (-1)))
  expect "i64 minimum" (isInt (-(2^63)) (checked .i64 (-(2^63))))
  expect "division truncates" (isInt (-2) (binary .div (.int .i53 (-7)) (.int .i53 3)))
  expect "remainder sign" (isInt (-1) (binary .rem (.int .i53 (-7)) (.int .i53 3)))
  expect "minimum i64 remainder fits" (isInt 0 (binary .rem (.int .i64 (-(2^63))) (.int .i64 (-1))))
  expect "minimum i64 quotient overflows" (isTrap .overflow (binary .div (.int .i64 (-(2^63))) (.int .i64 (-1))))
  expect "arithmetic right shift" (isInt (-1) (binary .shr (.int .i64 (-1)) (.int .i53 63)))
  expect "shift count" (isTrap .overflow (binary .shr (.int .u8 1) (.int .size 8)))
  expect "division zero" (isTrap .divideByZero (binary .div (.int .i53 1) (.int .i53 0)))
  expect "UTF8 empty and boundaries" ([[], [0], [194,128], [223,191], [224,160,128],
    [237,159,191], [239,191,191], [240,144,128,128], [244,143,191,191]].all validUtf8)
  expect "UTF8 invalid" ([ [128], [192,128], [224,159,191], [237,160,128], [240,143,191,191],
    [244,144,128,128], [245,128,128,128], [206], [256] ].all (fun b => !validUtf8 b))
  expect "unit pattern" ((bindings (.tuple []) .unit).isSome)
  expect "repeat output exhaustion is unknown" (match primitive "string.repeat" [.str [97], .int .size 1000001] with
    | .error (.unknown _) => true | _ => false)
  expect "empty repeat does not allocate by count" (match primitive "string.repeat" [.str [], .int .size (2^53-1)] with
    | .ok (.str []) => true | _ => false)
  let p : Program := ⟨[], [⟨"budget", .loop (.lit .unit)⟩]⟩
  let (result, _) := ((eval 20 p p.tests[0]!.body).run).run {}
  expect "exhaustion is unknown" (match result with | .error (.unknown _) => true | _ => false)
  let recursion : Program := ⟨[{ id := 0, params := [], body := .call 0 [] }], [⟨"frames", .call 0 []⟩]⟩
  let (result, _) := ((eval 1000 recursion recursion.tests[0]!.body).run).run {}
  expect "frame exhaustion is unknown" (match result with | .error (.unknown _) => true | _ => false)
  expect "binary64 signed zero" (Binary64.parse "-0" == Option.some Binary64.signBit)
  expect "binary64 ties to even" (Binary64.parse "9007199254740993" == Option.some (1076 * 2^52))
  expect "binary64 subnormal" (Binary64.parse "5e-324" == Option.some 1)
  expect "binary64 half-subnormal below" (Binary64.parse "2.4703282292062327e-324" == Option.some 0)
  expect "binary64 half-subnormal above" (Binary64.parse "2.4703282292062328e-324" == Option.some 1)
  expect "binary64 maximum" (Binary64.parse "1.7976931348623157e308" == Option.some (Binary64.infinity-1))
  expect "binary64 overflow" (Binary64.parse "1.7976931348623159e308" == Option.some Binary64.infinity)
  expect "decimal grammar" (["01", "+1", "1.", ".1", "1e", "1e+", "NaN", " 1"].all fun s => (Binary64.parse s).isNone)
  expect "NaN is not equal inside records" (!equalValue (.record 0 [("x", .f64 Binary64.nan)]) (.record 0 [("x", .f64 Binary64.nan)]))
  for bits in [0, Binary64.signBit, 1, 2^52-1, 2^52, 1076*2^52, Binary64.infinity-1] do
    expect "shortest decimal round trip" (Binary64.parse (Binary64.format bits) == Option.some bits)
  IO.println "semantics self-tests passed"
