/-!
Appended to the existing shape constructors by vector_ir.py, under raw/.
This is an executable measurement candidate, with no proof or receipt.
-- @ref LLP 0002.003#118-s4-the-route — scalar walker through the existing compiler; frozen pools.+-/

def vectorScalar := Ty.int .w64 .unsigned .size
def vectorLocal (n : Name) : Local := ⟨n, vectorScalar, n⟩
def vectorArgs (p limit : Expr) (mode : Nat) : List CallArg :=
  [.buffer "b", .value p, .value limit, .value (bits .w64 mode)]

-- Explicit primitive placeholder: its compiled body is replaced, not proved.
-- Five scalar result slots avoid claiming that lane128 is already lowered.
def vectorClass : Function := {
  name := "vector_class", declarationId := "vector-experiment-class"
  locals := [vectorLocal "p"]
  params := [.buffer ⟨"b", "u8", false⟩, .value "p"]
  results := List.replicate 5 vectorScalar
  body := .ret (List.replicate 5 (bits .w64 0))
}

def vectorScan : Function := {
  name := "vector_scan", declarationId := "vector-experiment-walker"
  locals := (["p", "limit", "mode", "ident", "digit", "space", "quote", "newline", "bits", "advance"]).map vectorLocal
  params := [.buffer ⟨"b", "u8", false⟩, .value "p", .value "limit", .value "mode"]
  results := [vectorScalar]
  body := block [
    .while .skip (bin .lt (loc "p") (loc "limit"))
      ⟨"vector_walk", [⟨.lit (.bool true), {}⟩],
        bin .sub (bin .add (loc "limit") (bits .w64 16)) (loc "p"), {}, [], [], []⟩ (block [
      .call ["ident", "digit", "space", "quote", "newline"] "vector_class"
        [.buffer "b", .value (loc "p")] {},
      .ite .skip (eq (loc "mode") (bits .w64 0)) (.assign "bits" (.unary .not .unsigned (loc "ident")))
        (.ite .skip (eq (loc "mode") (bits .w64 1)) (.assign "bits" (.unary .not .unsigned (loc "digit")))
          (.ite .skip (eq (loc "mode") (bits .w64 2)) (.assign "bits" (.unary .not .unsigned (loc "space")))
            (.ite .skip (eq (loc "mode") (bits .w64 3)) (.assign "bits" (loc "quote"))
              (.assign "bits" (loc "newline"))))),
      .assign "bits" (bin .shr (loc "bits") (bin .mul (bin .and (loc "p") (bits .w64 15)) (bits .w64 4))),
      .ite .skip (bin .ne (loc "bits") (bits .w64 0))
        (block [
          .assign "advance" (bin .add (loc "p")
            (bin .shr (.cast .w64 .unsigned (.unary .ctz .unsigned (loc "bits"))) (bits .w64 2))),
          .ite .skip (bin .lt (loc "advance") (loc "limit"))
            (.assign "p" (loc "advance")) (.assign "p" (loc "limit")), .breakLoop])
        (.assign "p" (bin .add (bin .or (loc "p") (bits .w64 15)) (bits .w64 1)))]),
    .ite .skip (bin .lt (loc "p") (loc "limit")) (.ret [loc "p"]) (.ret [loc "limit"])]
}

def vectorRewrite (function : Name) : Stmt → Stmt
  | .seq a b => .seq (vectorRewrite function a) (vectorRewrite function b)
  | .ite p c y n =>
    -- Exact source site: the ordinary whitespace branch in scan_line.
    if function == "scan_line" && ((reprStr p).splitOn "space at").length > 1 then
      .ite (vectorRewrite function p) c
        (block [.call ["i@1393"] "vector_scan" (vectorArgs (loc "i@1393") (loc "end@1289") 2) {}, .continueLoop])
        (vectorRewrite function n)
    else .ite (vectorRewrite function p) c (vectorRewrite function y) (vectorRewrite function n)
  | .while p c a b =>
    if a.name == "while@5479" then
      .call ["physical_end@5453"] "vector_scan" (vectorArgs (loc "physical_end@5453") (loc "n@4773") 4) {}
    else if ["while@1970", "while@2158", "while@2556"].contains a.name then
      .call ["i@1393"] "vector_scan" (vectorArgs (loc "i@1393") (loc "end@1289") 1) {}
    else if a.name == "while@2856" then
      .while (vectorRewrite function p) c a (block [
        .call ["i@1393"] "vector_scan" (vectorArgs (loc "i@1393") (loc "end@1289") 3) {},
        .ite .skip (bin .ge (loc "i@1393") (loc "end@1289")) .breakLoop .skip,
        vectorRewrite function b])
    else .while (vectorRewrite function p) c a (vectorRewrite function b)
  | s => s

def vectorProgram : Program := Id.run do
  let functions := lexerS3.functions.map fun fn =>
    if fn.name == "emit" then emitFlat fn
    else if fn.name == "ident_end" then compact { fn with body := block [
      .call ["i@857"] "vector_scan" (vectorArgs (loc "start@811") (loc "limit@824") 0) {}, .ret [loc "i@857"]] }
    else if ["scan_line", "lex_spans"].contains fn.name then
      scanLocals { fn with body := vectorRewrite fn.name fn.body }
    else fn
  let p := { lexerS3 with functions := functions ++ [vectorScan, vectorClass] }
  return { p with entry := { p.entry with frameBytes := frameBytes (plan p) + 16 } }

def vectorInlineProgram : Program := Id.run do
  let p := vectorProgram
  let functions := p.functions.map fun fn =>
    if fn.name == "ident_end" then scanLocals (inlineFn p.functions fn) else fn
  let functions := functions.map fun fn =>
    if ["scan_line", "lex_spans"].contains fn.name then
      scanLocals (inlineFn functions fn) else fn
  let p := { p with functions }
  return { p with entry := { p.entry with frameBytes := frameBytes (plan p) + 16 } }

def main (args : List String) : IO Unit := do
  exportShape "vector-ir" vectorProgram
  if args.contains "inline" then exportShape "vector-ir-inline" vectorInlineProgram
