import S6.SurfaceProgram
import S6.SurfaceExecute
import Validator.Showcase.LexerS3

/-!
[observed] Dev-only synthetic differential executions. This is executable evidence,
not a universal refinement. Whole passed buffers, padding, initialization bits,
scalar/record inouts and trap states are compared, including unused slots.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — freeze meanings before proof lanes.
-/
namespace S6.Tests.Full
open Validator Validator.Showcase.FragmentV1
open S6.Surface S6.Pilot
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def poolBase (i : Nat) : Addr := BitVec.ofNat 64 (2097152 + i*4096)
def input (bytes : List Nat) : EntryInput := {
  source := 4096, tokens := 8192, refusals := 16384, scratch := 32768, frames := 1048576,
  n := bytes.length, tokenCapacity := max 64 (2*bytes.length+1),
  pools := lexerS3.constants.zipIdx.map (fun (pool,i) => ⟨pool.name,poolBase i⟩) }

def poolByte (addr : Addr) : Option Byte :=
  (lexerS3.constants.zipIdx).findSome? fun (pool,i) =>
    if (poolBase i).toNat ≤ addr.toNat && addr.toNat < (poolBase i).toNat+pool.bytes.length then
      pool.bytes[addr.toNat-(poolBase i).toNat]?
    else none

def heap (bytes : List Nat) : State := {
  mem := fun addr =>
    if 4096 ≤ addr.toNat ∧ addr.toNat < 4096+bytes.length+64 then
      BitVec.ofNat 8 (bytes[addr.toNat-4096]?.getD 0)
    else (poolByte addr).getD (BitVec.ofNat 8 (addr.toNat % 251)),
  initialized := fun addr =>
    decide (4096 ≤ addr.toNat ∧ addr.toNat < 4096+bytes.length+64) ||
      (poolByte addr).isSome || addr.toNat % 7 == 0 }

def stateValue : Val := .record [
  ("ntok",Val.nat .size 0),("nref",Val.nat .size 0),("depth",Val.nat .size 0),
  ("line",Val.nat .u32 1),("base",Val.nat .size 0),("seen",Val.nat .size 0),
  ("first",Val.nat .u32 0),("second",Val.nat .u32 0)]

def context (bytes : List Nat) (extra : List (String × Val)) : Surface.Context :=
  let a := input bytes
  let c : Surface.Context := {
    locals := [("s",stateValue),("bad_col",Val.nat .u32 0),("start",Val.nat .size 0),
      ("begin",Val.nat .size 0),("limit",Val.nat .size bytes.length),("end",Val.nat .size bytes.length),
      ("scratch",Val.nat .size 0),("finish",Val.nat .size bytes.length),("n",Val.nat .size bytes.length),
      ("tok_cap",Val.nat .size a.tokenCapacity),("i",Val.nat .size 0),
      ("c",Val.nat .u8 65),("next",Val.nat .u8 61),("kind",Val.nat .u32 1),("col",Val.nat .size 1)],
    buffers := entryBuffers lexerS3 a, heap := heap bytes }
  extra.foldl (fun c (n,v) => c.set n v) c

def irValue : Val → Except String Value
  | .scalar _ v => .ok v | .bool b => .ok (.bool b)
  | _ => .error "expected scalarized source value"

def scalarized (c : Surface.Context) (n : String) : Except String Value := do
  let root := ((n.splitOn "@").head?).getD n
  let parts := n.splitOn "."
  let v ← (c.read root).mapError (fun e => reprStr e)
  let v ← if parts.length > 1 then (getField v (parts.getLast!)).mapError (fun e => reprStr e) else pure v
  irValue v

def inputs (fn : Validator.Showcase.FragmentV1.Function) (c : Surface.Context) : Except String (List (String × Value)) := do
  let names := fn.params.flatMap (fun p => match p with | .value n => [n] | .inout ns => ns | .buffer _ => [])
  names.mapM fun n => do pure (n,← scalarized c n)

def returnValues : Surface.Flow → Except String (List Value)
  | .normal | .returned .unit => .ok []
  | .returned (.optionSize v) => .ok (optionSizeValues v)
  | .returned (.record fs) => fs.mapM (fun (_,v) => irValue v)
  | .returned v => do pure [← irValue v]
  | _ => .error "escaped loop flow"

def comparedBuffers (fn : Validator.Showcase.FragmentV1.Function) (c : Surface.Context) : List Buffer :=
  c.buffers.filter fun b => b.role == .constant || fn.params.any (fun p => match p with
    | .buffer spec => spec.name == b.name | _ => false)

def bufferBytes (b : Buffer) : Nat := b.length * (if b.layout == "u8" then 1 else if b.layout == "Refusal" then 12 else 16)

def compareMemory (fn : Validator.Showcase.FragmentV1.Function) (entry final : Surface.Context) (ir : Config) : Except String Nat := do
  let mut compared := 0
  for b in comparedBuffers fn entry do
    -- Red zones supplement complete buffer comparison; they are not a sample of it.
    for offset in List.range (bufferBytes b + 32) do
      let addr := b.base - 16 + BitVec.ofNat 64 offset
      if ir.state.mem addr != final.heap.mem addr then
        throw s!"byte mismatch in {b.name} at {addr.toNat}"
      if ir.state.initialized addr != final.heap.initialized addr then
        throw s!"initialized-bit mismatch in {b.name} at {addr.toNat}"
      compared := compared+1
  pure compared

def compareInouts (fn : Validator.Showcase.FragmentV1.Function) (source : Surface.Context) (ir : Config) : Except String Unit := do
  for param in fn.params do
    match param with
    | .inout ns =>
      for n in ns do
        let expected ← scalarized source n
        let actual ← ir.frame.read ir.state n
        if actual != expected then throw s!"inout mismatch: {n}"
    | _ => pure ()

structure Case where
  name : String
  function : String
  bytes : List Nat := []
  extra : List (String × Val) := []
  trap : Bool := false
  expectedCode : Option String := none
  -- Frozen IR safety clauses inside annotations collapse expression overflow
  -- into annotationFailure; Pilot propagates E_OVERFLOW. Record that loss of
  -- diagnostic detail explicitly, never change the surface code to hide it.
  annotationExpressionTrap : Bool := false
  buffers : Option (List Buffer) := none

def compare (test : Case) : Except String Nat := do
  let fn ← lexerS3.function test.function
  let surface ← (fullProgram.find? (·.name == test.function)).toExcept "missing surface function"
  let entry := context test.bytes test.extra
  let entry := match test.buffers with | none => entry | some bs => {entry with buffers := bs}
  let ir ← start lexerS3 fn.name (← inputs fn entry) entry.buffers entry.heap.mem entry.heap.initialized
  let actual := run lexerS3 500000 ir
  let m ← (executeOutcome fullLayouts fullProgram 500000 surface.body entry).mapError (fun e => reprStr e)
  if !m.stack.isEmpty then throw "source search stopped inside a continuation"
  match actual.outcome,m.control with
  | .returned values,.flow flow =>
    if test.trap then throw "expected a trap, both returned"
    let expected ← returnValues flow
    if values != expected then throw s!"return mismatch: IR {reprStr values}, source {reprStr expected}"
  | .guardFailure _ code,.failed (.trap expected) =>
    if !test.trap then throw s!"unexpected trap: {code}"
    if code != expected then throw s!"trap mismatch: IR {code}, source {expected}"
    if test.expectedCode != some expected then throw s!"wrong independently expected trap code: {expected}"
  | .annotationFailure kind _,.failed (.trap expected) =>
    let code := match kind with | .invariant => "E_INVARIANT_FAILED" | _ => "E_DECREASES_FAILED"
    if !test.trap || test.expectedCode != some expected then
      throw s!"annotation trap mismatch: IR {code}, source {expected}"
    if test.annotationExpressionTrap then
      if kind != .invariant || expected != "E_OVERFLOW" then throw "wrong annotation expression trap"
    else if code != expected then throw s!"annotation code mismatch: IR {code}, source {expected}"
  | ir,source => throw s!"outcome mismatch: IR {reprStr ir}, source control tag {match source with
      | .failed e => reprStr e | .flow f => reprStr f | _ => "unfinished"}"
  compareInouts fn m.context {actual.config with frame := ir.frame}
  compareMemory fn entry m.context actual.config

def bytes (s : String) : List Nat := s.toUTF8.toList.map UInt8.toNat

def textCase (function text : String) : Case := {name := function ++ ": " ++ text,function := function,bytes := bytes text}

def cases : List Case :=
  (List.range 256).flatMap (fun c => ["letter","digit","hex","space","word"].map (fun fn =>
    {name := s!"{fn}({c})",function := fn,extra := [("c",Val.nat .u8 c)]})) ++
  (List.range 312).map (fun i => {
    name := s!"threshold_digit({i})",function := "threshold_digit",
    extra := [("i",Val.nat .size i)]}) ++
  (List.range 128).flatMap (fun c => [0,61,38,124,62].map (fun next =>
    {name := s!"punct({c},{next})",function := "punct",extra := [("c",Val.nat .u8 c),("next",Val.nat .u8 next)]})) ++
  [textCase "at" "a",{name := "at out of bounds returns zero",function := "at",extra := [("i",Val.nat .size 100)]},
   textCase "declaration" "component X",textCase "declaration" "font X",textCase "declaration" "fn f",
   textCase "declaration" "shape X",textCase "declaration" "style X",textCase "declaration" "test X",
   textCase "declaration" "foo",textCase "declaration" "testcase",
   textCase "vendor_end" "-webkit-color = 1",textCase "vendor_end" "-apple-x=1",
   textCase "vendor_end" "-exact-x=1",textCase "vendor_end" "-exact-x==1",textCase "vendor_end" "-webkit-1=1",
   textCase "trimmed_end" "x \t\r",textCase "trimmed_end" "x 　",textCase "trimmed_end" "",
   textCase "number_overflows" "1e308",textCase "number_overflows" "1e309",
   textCase "number_overflows" "1.7976931348623157e308",textCase "number_overflows" "1.7976931348623159e308",
   textCase "number_overflows" "1e-309",textCase "number_overflows" "0e99999",
   textCase "number_overflows" "9e99999",textCase "number_overflows" "1.2e+3",
   textCase "number_overflows" "1e6553500000000000",textCase "number_overflows" "000.000e99",
   {textCase "number_overflows" "1e/" with trap := true,expectedCode := some "E_OVERFLOW"},
   textCase "scan_line" "-webkit-color = 1",textCase "scan_line" "-apple-color=2",
   textCase "scan_line" "-exact-x = 3",textCase "scan_line" "-webkit-color==1",
   textCase "scan_line" "-webkit-1=1",textCase "scan_line" "-unknown-x=1",
   {textCase "scan_line" "a" with
     name := "scan_line invariant before false condition",trap := true,
     expectedCode := some "E_INVARIANT_FAILED",extra := [("end",Val.nat .size 66),("start",Val.nat .size 66)]},
   {textCase "scan_line" "a" with
     name := "scan_line end beyond source length",trap := true,
     expectedCode := some "E_INVARIANT_FAILED",extra := [("end",Val.nat .size 66)]},
   {textCase "template_end" "`x`" with
     name := "template invariant checked addition overflow",trap := true,
     expectedCode := some "E_OVERFLOW",annotationExpressionTrap := true,extra := [("limit",Val.nat .size 9007199254740991)]},
   {textCase "ident_end" "abc" with
     name := "identifier invariant at loop entry",trap := true,
     expectedCode := some "E_INVARIANT_FAILED",extra := [("limit",Val.nat .size 68)]},
   textCase "scan_line" "font X",textCase "scan_line" "a=1.2e3 // comment",
   textCase "scan_line" "1e999",textCase "scan_line" "\"a\\n\" + #abc",
   textCase "scan_line" "`unclosed",textCase "scan_line" "`a ${\"b\"} c`",textCase "scan_line" "\"bad\\q\"",
   textCase "scan_line" "\"unclosed",textCase "scan_line" "#ab",
   {textCase "scan_line" "a" with
     name := "scan_line subtraction trap",trap := true,expectedCode := some "E_OVERFLOW",
     extra := [("s",.record [("ntok",Val.nat .size 0),("nref",Val.nat .size 0),
       ("depth",Val.nat .size 0),("line",Val.nat .u32 1),("base",Val.nat .size 1),
       ("seen",Val.nat .size 0),("first",Val.nat .u32 0),("second",Val.nat .u32 0)])]},
   {textCase "scan_line" "a" with
     name := "scan_line nested emit bounds trap",trap := true,expectedCode := some "E_INDEX_OUT_OF_RANGE",
     buffers := some ((context (bytes "a") []).buffers.map (fun b => if b.name == "toks" then {b with length := 0} else b))},
   {textCase "emit" "a" with
     name := "emit shift trap retains three stores",trap := true,expectedCode := some "E_OVERFLOW",
     extra := [("col",Val.nat .size 16777216)]},
   textCase "lex_spans" "",textCase "lex_spans" "font X\n  a=1\n  b=2\nx=3\n",
   textCase "lex_spans" "font X\n  a=1\n",textCase "lex_spans" "a=(\nfont X\n",
   textCase "lex_spans" "a=`a ${\"b\"} c`\nb=#abc\n",
   textCase "lex_spans" "font X\n  a=1\n \"bad\\q\"\nb=2\n",
   textCase "lex_spans" "font X\n\ta=1\nb=2\n",
   textCase "lex_spans" (String.join (List.replicate 22 "?@\n")),
   {textCase "lex_spans" "a" with
     name := "lex_spans assertion trap",trap := true,expectedCode := some "E_ASSERT_FAILED",
     extra := [("tok_cap",Val.nat .size 0)]}]

#eval do
  let mut passed := 0
  let mut compared := 0
  for test in cases do
    match compare test with
    | .ok n => passed := passed+1; compared := compared+n
    | .error e => throw (IO.userError (test.name ++ ": " ++ e))
  IO.println s!"full surface/frozen-IR executions: {passed}/{cases.length}; {compared} byte+init comparisons"

end S6.Tests.Full
