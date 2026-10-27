import S6.SurfaceExecute
import S6.FrameRefinement
import Validator.Showcase.LexerLeaf.Scanners.TemplateEnd

/-!
[observed] Dev-only synthetic construct/branch regressions. Concrete execution
is evidence about these inputs; it is not the missing universal headline.
-- @ref LLP 0002.003.001#8-the-s6-pilot — exercise all template paths without branch-specific source histories.
-/
namespace S6.Tests.Template
open Validator Validator.Showcase.FragmentV1
open S6.Surface S6.Pilot Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

def program : Surface.Program := frame :: predicates

def input (bytes : List Nat) : EntryInput := {
  source := 4096, tokens := 8192, refusals := 16384, scratch := 32768, frames := 65536,
  n := bytes.length, tokenCapacity := 32 }

def heap (bytes : List Nat) : State := {
  mem := fun addr => if 4096 ≤ addr.toNat ∧ addr.toNat < 4096+bytes.length+64 then
    BitVec.ofNat 8 (bytes[addr.toNat-4096]?.getD 0) else 170
  initialized := fun addr => decide (4096 ≤ addr.toNat ∧ addr.toNat < 4096+bytes.length+64) }

def entry (bytes : List Nat) : Surface.Context :=
  ⟨[("start",Val.nat .size 0),("limit",Val.nat .size bytes.length),("scratch",Val.nat .size 0)],
    [sourceBuffer (input bytes),tokenBuffer (input bytes)],heapView (heap bytes),[]⟩

private def resultValues : Surface.Flow → Option (List Value)
  | .returned (.optionSize v) => some (optionSizeValues v)
  | _ => none

def compare (bytes : List Nat) : Bool :=
  match execute layouts program 500 templateEnd.body (entry bytes),
    start lexerS3 "template_end"
      [("start@1450",u64 0),("limit@1463",u64 bytes.length),("scratch@1476",u64 0)]
      [sourceBuffer (input bytes),tokenBuffer (input bytes)] (heap bytes).mem (heap bytes).initialized with
  | .ok (flow,source), .ok ir =>
    let actual := run lexerS3 10000 ir
    match actual.outcome, resultValues flow with
    | .returned vs, some expected =>
      vs == expected &&
      ((List.range 512).map (8192+·) ++ (List.range (bytes.length+64)).map (4096+·)).all
        (fun addr => actual.config.state.mem (BitVec.ofNat 64 addr) == source.heap.mem (BitVec.ofNat 64 addr) &&
          actual.config.state.initialized (BitVec.ofNat 64 addr) == source.heap.initialized (BitVec.ofNat 64 addr))
    | _, _ => false
  | _, _ => false

def cases : List (String × List Nat) := [
  ("exhaust",[96]), ("close",[96,96]), ("escape",[96,92,96,96]),
  ("zero plain",[96,65,96]), ("dollar plain",[96,36,65,96]),
  ("dollar push and brace pop",[96,36,123,125,96]),
  ("brace up and down",[96,36,123,123,125,125,96]),
  ("nested tick push and pop",[96,36,123,96,96,125,96]),
  ("quote next",[96,36,123,34,65,34,125,96]),
  ("quote none",[96,36,123,34,65]),
  ("quote escape",[96,36,123,34,92,34,34,125,96]),
  ("quote overshoot",[96,36,123,34,92]),
  ("depth plain",[96,36,123,65,125,96]), ("dollar boundary",[96,36])]

#eval do
  let mut passed := 0
  for (name,bytes) in cases do
    if compare bytes then passed := passed+1
    else throw (IO.userError ("template surface/IR regression: " ++ name))
  IO.println s!"template branch executions: {passed}/{cases.length} passed (bytes and init on compared regions)"

-- An early return in the inner loop bypasses both invalid suffixes.
private def trueExpr : Surface.Expr := .binary .eq (.num .size 0) (.num .size 0)
example (c : Surface.Context) : Exec layouts program
    [.loop trueExpr trueExpr (.num .size 0)
      [.loop trueExpr trueExpr (.num .size 0)
        [.earlyReturn .noneSize,.set (.local "bad") (.var "absent")],
       .set (.local "bad") (.var "absent")],.result (.someSize (.num .size 1))]
    c (.returned (.optionSize none)) c := by
  apply Exec.loopReturn (fuel := 2) (by rfl)
  apply Exec.loopReturn (fuel := 2) (by rfl)
  exact Exec.earlyReturn (fuel := 1) (by rfl)

-- The inner break is consumed by that loop, leaving the outer return active.
example (c : Surface.Context) : Exec layouts program
    [.loop trueExpr trueExpr (.num .size 0)
      [.loop trueExpr trueExpr (.num .size 0) [.breakLoop],.earlyReturn .noneSize]]
    c (.returned (.optionSize none)) c := by
  apply Exec.loopReturn (fuel := 2) (by rfl)
  exact Exec.loopBreak (fuel := 2) (by rfl) Exec.breakLoop (Exec.earlyReturn (fuel := 1) (by rfl))

-- Continue consumes the current body's suffix and retests the updated cursor.
private def counter (i : Nat) : Surface.Context := ⟨[("i",Val.nat .size i)],[],heap [],[]⟩
example : Exec layouts program
    [.loop (.binary .lt (.var "i") (.num .size 1)) trueExpr (.num .size 0)
      [.addAssign (.local "i") (.num .size 1),.continueLoop,.result (.var "absent")],.result .noneSize]
    (counter 0) (.returned (.optionSize none)) (counter 1) := by
  apply Exec.loopContinue (fuel := 2) (middle := counter 1) (by rfl)
  · apply Exec.addAssign (fuel := 1) (dst := .local "i")
      (x := Val.nat .size 0) (y := Val.nat .size 1) (v := Val.nat .size 1)
      (by rfl) (by rfl) (by rfl) (by rfl) (by rfl)
    exact Exec.continueLoop
  · exact Exec.loopFalse (fuel := 2) (by rfl) (Exec.result (fuel := 1) (by rfl))

-- Conditional expressions evaluate only the chosen arm, including Option<size>.
example (c : Surface.Context) : Surface.eval layouts program 4 c
    (.conditional trueExpr (.someSize (.num .size 7)) (.var "absent")) =
    .ok (.optionSize (some 7)) := rfl

-- Failed alias reservations are discovered during ordered argument capture.
private def aliasContext : Surface.Context :=
  ⟨[("xs",.buffer (tokenBuffer (input [96]))),("ys",.buffer (tokenBuffer (input [96])))],[],heap [96],[]⟩
example : capture layouts program 8 aliasContext
    [⟨"a",.tokens,true⟩,⟨"b",.tokens,true⟩] [.var "xs",.var "ys"] =
    .error (.trap "E_ACCESS_CONFLICT") := rfl
example : capture layouts program 8 aliasContext
    [⟨"a",.tokens,true⟩,⟨"b",.int .u32,false⟩] [.var "xs",.element "ys" (.num .size 0) "start"] =
    .error (.trap "E_ACCESS_CONFLICT") := rfl
example : capture layouts program 8 aliasContext
    [⟨"a",.tokens,false⟩,⟨"b",.tokens,true⟩] [.var "xs",.var "ys"] =
    .error (.trap "E_ACCESS_CONFLICT") := rfl
example : (capture layouts program 8 aliasContext [⟨"a",.tokens,false⟩] [.var "xs"]) =
    .ok [("a",.buffer {tokenBuffer (input [96]) with writable := false})] := rfl

end S6.Tests.Template
