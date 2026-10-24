import Laser
open Laser

-- Fixed model limits must never certify a source call as trap-free.
example : ¬ Shallow.safe (.error (.unknown "function frame budget exhausted")) := by simp [Shallow.controlSafe, Shallow.safe]
example : ¬ Shallow.controlSafe (.error (.unknown "function frame budget exhausted")) := by simp [Shallow.controlSafe, Shallow.safe]
example : ¬ Shallow.safe (.error (.unknown "step budget exhausted")) := by simp [Shallow.safe]
example : Shallow.safe (.error (.unknown "loop fuel exhausted")) := by simp [Shallow.safe]
example (body : Shallow.Action) :
    ¬ Shallow.safe ((Shallow.call [] [] body).run.run { depth := 128 }).1 := by
  change ¬ Shallow.safe (.error (.unknown "function frame budget exhausted"))
  simp [Shallow.safe]

private def expect (name : String) (b : Bool) : IO Unit :=
  unless b do throw (IO.userError s!"semantic regression: {name}")

private def isTrap (t : Trap) (r : Except Outcome Value) : Bool :=
  match r with | .error (.trap u) => t == u | _ => false

private def isInt (n : Int) (r : Except Outcome Value) : Bool :=
  match r with | .ok (.int _ m) => n == m | _ => false

private def guardExpr : Expr := .resource 0 100 ["n"] [("n", .lit (.int .i53 0))]
private def guardClose : Function := {
  id := 100, params := [(0, false, false)], body := .block [
    .assign (.field (.var 0) "n") (.some .add) (.lit (.int .i53 1)),
    .variant "Result" 0 "Ok" [.lit .unit]] }

private def resourceChecks : IO Unit := do
  let constructors : List Value := [.int .i53 3, .f64 0, .bool true, .str [97], .bytes [97],
    .unit, .tuple [.int .i53 3], .list [.int .i53 3], .variant "E" 0 "A" [],
    .record 1 [("x", .int .i53 3)], .resource 0, .range .i53 0 3 false]
  expect "every constructor has reflexive equality" (constructors.all fun v => equalValue v v)
  expect "different constructors never equal" ((constructors.zipIdx).all fun (v, i) =>
    (constructors.zipIdx).all fun (w, j) => i == j || !equalValue v w)
  expect "range endpoints and flag are exact" (
    !equalValue (.range .i53 0 3 false) (.range .i53 0 5 false) &&
    !equalValue (.range .i53 0 3 false) (.range .i53 1 3 false) &&
    !equalValue (.range .i53 0 3 false) (.range .i53 0 3 true) &&
    !equalValue (.range .i53 0 3 false) (.range .size 0 3 false))
  expect "integer kinds and field names are exact" (
    !equalValue (.int .i53 0) (.int .size 0) &&
    !equalValue (.record 1 [("x", .unit)]) (.record 1 [("y", .unit)]))
  expect "incomparable constructors are invalid" (match compareValue .unit (.bool false) with
    | .error (.invalid _) => true | _ => false)
  expect "NaN structural order is invalid" (match compareValue (.list [.f64 Binary64.nan]) (.list [.f64 Binary64.nan]) with
    | .error (.invalid _) => true | _ => false)
  expect "resource identity" (equalValue (.resource 1) (.resource 1) &&
    !equalValue (.resource 1) (.resource 2) && (match compareValue (.resource 1) (.resource 2) with | .ok .lt => true | _ => false))
  let p : Program := ⟨[guardClose], []⟩
  let body := Expr.block [.bind (.bind 1 .wild) guardExpr,
    .bind (.bind 2 .wild) (.close (.var 1)), .tuple [.var 2, .close (.var 1)]]
  let (result, state) := ((eval 1000 p body).run).run {}
  expect "first close returns Result; double close returns unit and runs body once" (match result with
    | .ok (.tuple [first, second]) => equalValue first (ok .unit) && equalValue second .unit &&
      state.resourceTrace == [("open", 0), ("close", 0)] &&
      (state.resources[0]?).any (fun r => equalValue r.fields (.record 0 [("n", .int .i53 1)]))
    | _ => false)
  let (result, _) := ((closeResource 1000 p (.resource 0)).run).run { state with depth := 128 }
  expect "closed fast path charges a frame" (match result with | .error (.unknown _) => true | _ => false)
  let recursive := { guardClose with body := .close (.var 0) }
  let (result, state) := ((eval 1000 ⟨[recursive], []⟩ body).run).run {}
  expect "recursive close charges frames and restores depth" (match result with
    | .error (.unknown _) => state.depth == 0 | _ => false)
  let failed := Expr.cleanup [1] [.bind (.bind 1 .wild) guardExpr, .assert (.lit (.bool false)) .none]
  let (result, state) := ((eval 1000 p failed).run).run {}
  expect "assertion failure skips Laser cleanup" (match result with
    | .error (.failed _) => state.resourceTrace == [("open", 0)] | _ => false)
  let pair (n : Int) := Expr.tuple [.var 1, .lit (.int .i53 n)]
  let assertion := Expr.assert (.binary .eq (pair 0) (pair 1)) .none
  let beforeCleanup := Expr.cleanup [1] [.bind (.bind 1 .wild) guardExpr, assertion]
  let closed := Expr.block [.bind (.bind 1 .wild) guardExpr, .close (.var 1), assertion]
  for (body, isOpenText) in [(beforeCleanup, "true"), (closed, "false")] do
    let j := Observe.verdict p ⟨"evidence", body⟩ "fixture"
    let values := (j.getObjVal? "values").toOption.map Lean.Json.compress
    let expected := "[[{\"resource\":0,\"open\":" ++ isOpenText ++ "},0],[{\"resource\":0,\"open\":" ++ isOpenText ++ "},1]]"
    expect s!"resource evidence snapshots open flag recursively: {values}"
      (values == (Lean.Json.parse expected).toOption.map Lean.Json.compress)
  let reverse := Expr.cleanup [1, 2, 3] [
    .bind (.bind 1 .wild) guardExpr, .bind (.bind 2 .wild) guardExpr, .bind (.bind 3 .wild) guardExpr]
  let (_, state) := ((eval 1000 p reverse).run).run {}
  expect "cleanup order is reverse checked order" (state.resourceTrace ==
    [("open", 0), ("open", 1), ("open", 2), ("close", 2), ("close", 1), ("close", 0)])


private def clauseExpect (name : String) (b : Bool) : IO Unit :=
  unless b do throw (IO.userError s!"clause regression: {name}")

private def failedMeasure : Except Outcome Value → Bool
  | .error (.checkedFailure .decreases _) => true
  | _ => false

def clauseTests : IO Unit := do
  let p : Program := ⟨[], []⟩
  let breakCond := Expr.block [.breakTo "w" (.lit .unit), .lit (.bool true)]
  let deepBreak := evalWhileSpec 100 p (some "w") [.lit (.bool true)] none breakCond (.lit .unit) none
  let shallowBreak := Shallow.whileChecked 100 (some "w") [Shallow.predicate (pure (.bool true))] none
    (Shallow.block [throw (.breakTo "w" .unit), pure (.bool true)]) (pure .unit)
  for result in [(deepBreak.run.run {}).1, (shallowBreak.run.run {}).1] do
    clauseExpect "own named break from condition is consumed" (match result with | .ok .unit => true | _ => false)
  let s : Store := { env := [(0, ⟨0, [], false⟩)], cells := #[.int .i53 0] }
  let cond := Expr.block [
    .ifE (.binary .eq (.var 0) (.lit (.int .i53 0)))
      (.block [.assign (.var 0) none (.lit (.int .i53 1)), .continueTo "w"]) (.lit .unit),
    .lit (.bool true)]
  let deepContinue := evalWhileSpec 100 p (some "w") [] (some (.lit (.int .i53 (-1)))) cond (.lit .unit) none
  let shallowCond := Shallow.block [
    Shallow.branch (Shallow.bin .eq (Shallow.read 0) (pure (.int .i53 0)))
      (Shallow.block [Shallow.assign (lookup 0) none (pure (.int .i53 1)), throw (.continueTo "w")]) (pure .unit),
    pure (.bool true)]
  let shallowContinue := Shallow.whileChecked 100 (some "w") []
    (some (Shallow.predicate (pure (.int .i53 (-1))))) shallowCond (pure .unit)
  clauseExpect "deep own continue reaches next head and measure" (failedMeasure (deepContinue.run.run s).1)
  clauseExpect "shallow own continue reaches next head and measure" (failedMeasure (shallowContinue.run.run s).1)
  let identity : Function := { id := 0, params := [], body := .var 0 }
  clauseExpect "contract has only one fuel decrement" (match (contracted 2 p identity).run.run s |>.1 with
    | .ok (.int .i53 0) => true | _ => false)
  let bump : Shallow.Action := do
    let _ ← Shallow.assign (lookup 0) (some .add) (pure (.int .i53 1))
    Shallow.read 0
  clauseExpect "strict operands run once in order" (match (Shallow.operands .sub bump bump).run.run s |>.1 with
    | .ok (.int .i53 (-1), [.int .i53 1, .int .i53 2]) => true | _ => false)
  clauseExpect "predicate keeps short circuit and one observation" (match
      (Shallow.predicate (Shallow.bin .or (pure (.bool true)) (throw (.trap .divideByZero)))).run.run s |>.1 with
    | .ok (.bool true, [.bool true]) => true | _ => false)

def main : IO Unit := do
  for text in ["-0", "0", "618970019642690200000000000", "0.00000005960464477539063",
      "0.30000000000000004"] do
    let bits := (Binary64.parse text).getD 0
    expect s!"float Display remains text: {text}" (Binary64.format bits == text)
  -- Operand evidence now preserves bits; Display is only a human-facing surface.
  let operand := fun bits => (Value.f64 bits).json (fun _ => false)
  expect "negative zero operand bits" (operand Binary64.signBit == Lean.toJson "9223372036854775808")
  expect "signed zero operand evidence is distinct" (operand 0 != operand Binary64.signBit)
  expect "NaN sign operand evidence is distinct" (operand Binary64.nan != operand (Binary64.nan + Binary64.signBit))
  expect "NaN payload operand evidence is distinct" (operand Binary64.nan != operand (Binary64.nan + 1))
  expect "i53 overflow" (isTrap .overflow (checked .i53 (2^53)))
  expect "size underflow" (isTrap .overflow (checked .size (-1)))
  expect "i64 minimum" (isInt (-(2^63)) (checked .i64 (-(2^63))))
  expect "division truncates" (isInt (-2) (binary .div (.int .i53 (-7)) (.int .i53 3)))
  expect "remainder sign" (isInt (-1) (binary .rem (.int .i53 (-7)) (.int .i53 3)))
  expect "minimum i64 remainder fits" (isInt 0 (binary .rem (.int .i64 (-(2^63))) (.int .i64 (-1))))
  expect "minimum i64 quotient overflows" (isTrap .overflow (binary .div (.int .i64 (-(2^63))) (.int .i64 (-1))))
  expect "arithmetic right shift" (isInt (-1) (binary .shr (.int .i64 (-1)) (.int .i53 63)))
  expect "shift count" (isTrap .overflow (binary .shr (.int .u8 1) (.int .size 8)))
  for op in [BinOp.shl, .shr] do
    expect "i53 count 53 is valid" (isInt 0 (binary op (.int .i53 0) (.int .size 53)))
    expect "i53 count 54 overflows" (isTrap .overflow (binary op (.int .i53 0) (.int .size 54)))
    expect "i53 negative count overflows" (isTrap .overflow (binary op (.int .i53 0) (.int .i53 (-1))))
  expect "i53 result range still checked" (isTrap .overflow (binary .shl (.int .i53 1) (.int .size 53)))
  expect "i53 sign-extended shift" (isInt (-1) (binary .shr (.int .i53 (-(2^53-1))) (.int .size 53)))
  expect "size count 53 still overflows" (isTrap .overflow (binary .shr (.int .size 0) (.int .size 53)))
  let s : Store := { env := [(0, ⟨0, [], false⟩)], cells := #[.list [.int .u8 1]] }
  for values in [[], [.int .u8 9]] do
    let index := Expr.block [.assign (.var 0) none (.list (values.map fun v => match v with | .int k n => .lit (.int k n) | _ => .lit .unit)), .lit (.int .size 0)]
    let shallowIndex := Shallow.block [Shallow.assign (lookup 0) none (pure (.list values)), pure (.int .size 0)]
    let a := ((eval 100 ⟨[], []⟩ (.index (.var 0) index)).run.run s).1
    let b := ((Shallow.index ⟨Shallow.read 0, some (lookup 0)⟩ shallowIndex).run.run s).1
    for r in [a, b] do
      expect "index reads after its own write" (if values.isEmpty then isTrap .indexOutOfRange r else isInt 9 r)
  let empty : Store := { s with cells := #[.list []] }
  let zero := Shallow.lit (.int .size 0)
  let repair := Expr.block [.assign (.var 0) none (.list [.list [.lit (.int .u8 9)]]), .lit (.int .size 0)]
  let shallowRepair := Shallow.block [Shallow.assign (lookup 0) none (pure (.list [.list [.int .u8 9]])), zero]
  let base : Shallow.Arg := ⟨Shallow.index ⟨Shallow.read 0, some (lookup 0)⟩ zero,
    some (Shallow.indexPlace (lookup 0) zero)⟩
  for (r, after) in [((eval 100 ⟨[], []⟩ (.index (.index (.var 0) (.lit (.int .size 0))) repair)).run.run empty),
      ((Shallow.index base shallowRepair).run.run empty)] do
    expect "invalid parent traps before outer index writes" (isTrap .indexOutOfRange r &&
      (after.cells[0]?).any (fun v => equalValue v (.list [])))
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
  expect "decimal grammar" (["01", "+1", "1.", ".1", "1e", "1e+", "1e+-1", "1e-+1", "1e++1", "1e--1", "NaN", " 1"].all fun s => (Binary64.parse s).isNone)
  for text in ["01", "1e+-1"] do
    let number := Value.record 0 [("lexeme", .str (utf8 text))]
    expect "invalid Number float traps" (isTrap .typeMismatch (primitive "number.to_f64" [number]))
    expect "invalid Number integer returns Err" (match primitive "number.to_i53" [number] with
      | .ok (.variant "Result" 1 _ _) => true | _ => false)
  expect "NaN is not equal inside records" (!equalValue (.record 0 [("x", .f64 Binary64.nan)]) (.record 0 [("x", .f64 Binary64.nan)]))
  for bits in [0, Binary64.signBit, 1, 2^52-1, 2^52, 1076*2^52, Binary64.infinity-1] do
    expect "shortest decimal round trip" (Binary64.parse (Binary64.format bits) == Option.some bits)
  for (bits, expected) in [(1112*2^52, "618970019642690200000000000"),
      (999*2^52, "0.00000005960464477539063")] do
    expect "shortest decimal at asymmetric power of two" (Binary64.format bits == expected &&
      Binary64.format (bits + Binary64.signBit) == "-" ++ expected)
  resourceChecks
  clauseTests
  IO.println "semantics self-tests passed"
