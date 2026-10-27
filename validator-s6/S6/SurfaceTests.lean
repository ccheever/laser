import S6.SurfaceTraps
import S6.SurfaceEmitRun

-- @ref LLP 0002.003#4-sequence-gates-and-cost — kernel-checked boundary regressions for S6.
namespace S6.Tests
open Validator Validator.Showcase.FragmentV1
open S6.Surface S6.Pilot
open Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

private def heap : State := {mem := fun _ => 0,initialized := fun _ => false}
private def empty : Surface.Context := ⟨[],[],heap,[]⟩

-- A skipped operand would fail by reading an absent descriptor.
example : Surface.eval layouts predicates 16 empty
    (.binary .andThen (.binary .eq (.num .u8 0) (.num .u8 1)) (.index "absent" (.num .size 0))) =
    .ok (.bool false) := rfl
example : Surface.eval layouts predicates 16 empty
    (.binary .orElse (.binary .eq (.num .u8 0) (.num .u8 0)) (.index "absent" (.num .size 0))) =
    .ok (.bool true) := rfl

-- Overflow is checked before a bit-vector result could wrap to zero.
example : checkedBinary .add (Val.nat .size 9007199254740991) (Val.nat .size 1) =
    .error (.trap "E_OVERFLOW") := rfl
example : checkedBinary .shl (Val.nat .u32 16777216) (Val.nat .i53 8) =
    .error (.trap "E_OVERFLOW") := rfl
-- Zero cannot overflow the result: these isolate the source shift-count limits.
example : checkedBinary .shl (Val.nat .size 0) (Val.nat .i53 52) =
    .ok (Val.nat .size 0) := rfl
example : checkedBinary .shl (Val.nat .size 0) (Val.nat .i53 53) =
    .error (.trap "E_OVERFLOW") := rfl
example : checkedBinary .shl (Val.nat .i53 0) (Val.nat .i53 53) =
    .ok (Val.nat .i53 0) := rfl
example : checkedBinary .shl (Val.nat .i53 0) (Val.nat .i53 54) =
    .error (.trap "E_OVERFLOW") := rfl
example : Surface.eval layouts predicates 8 empty (.unwrap (.tryU32 (.num .size 4294967296))) =
    .error (.trap "E_UNWRAP_NONE") := rfl
example : Surface.eval layouts predicates 8 empty (.unwrap (.tryU32 (.num .size 4294967295))) =
    .ok (Val.nat .u32 4294967295) := rfl

private def a : EntryInput := {
  source := 0, tokens := 0, refusals := 0, scratch := 0, frames := 0, n := 0, tokenCapacity := 1 }
private def state : LexState := ⟨0,0,0,0,0,0,0,0⟩

-- The first invalid conversion traps after reserving the target, before a byte
-- is written. This is outside the successful helper contract on purpose.
example : ErasedTraps layouts predicates emit.body (emitContext a heap state 1 4294967296 0 1)
    "E_UNWRAP_NONE" (emitContext a heap state 1 4294967296 0 1) := by
  apply ErasedTraps.branch (fuel := 3) (b := true) (by rfl)
  apply ErasedTraps.head (fuel := 32)
  apply ErasedStmtTrap.rhs (dst := .memory (tokenBuffer a) (tokenField "start" 0) 0)
  · rfl
  · rfl

-- Target checks precede the invalid conversion if the list is empty.
private def noTokens : EntryInput := {a with tokenCapacity := 0}
example : ErasedTraps layouts predicates emit.body (emitContext noTokens heap state 1 4294967296 0 1)
    "E_INDEX_OUT_OF_RANGE" (emitContext noTokens heap state 1 4294967296 0 1) := by
  apply ErasedTraps.branch (fuel := 3) (b := true) (by rfl)
  apply ErasedTraps.head (fuel := 32)
  apply ErasedStmtTrap.place
  rfl

-- Refusal suppresses even invalid conversions and an empty output buffer.
example : ErasedExec layouts predicates emit.body
    (emitContext noTokens heap {state with nref := 1} 1 4294967296 0 1) .normal
    (emitContext noTokens heap {state with nref := 1} 1 4294967296 0 1) := by
  apply ErasedExec.branch (fuel := 3) (b := false) (by rfl)
  exact .nil

private def irProgram : Validator.Showcase.FragmentV1.Program :=
  {memoryProgram layouts with functions := [LaserFragment.fn_933]}

private def irStart (input : EntryInput) (begin finish col : Nat) : Validator.Showcase.FragmentV1.EvalM Config :=
  start irProgram "emit" (emitEnv 1 begin finish col state) [tokenBuffer input] heap.mem heap.initialized

private def irReady (input : EntryInput) (begin finish col : Nat) : Bool :=
  match irStart input begin finish col with | .ok _ => true | .error _ => false

private def irConfig (input : EntryInput) (begin finish col : Nat) : Config :=
  match irStart input begin finish col with
  | .ok c => c
  | .error _ => ⟨heap,⟨"",[],[],[]⟩,[],[]⟩

-- These reduce the frozen IR itself, not an imitation of emit's guards.
example : irReady a 4294967296 0 1 = true ∧
    (run irProgram 400 (irConfig a 4294967296 0 1)).outcome =
      .guardFailure ⟨"lexer.lsr",51,26,[]⟩ "E_UNWRAP_NONE" := by decide

example : irReady noTokens 4294967296 0 1 = true ∧
    (run irProgram 400 (irConfig noTokens 4294967296 0 1)).outcome =
      .guardFailure ⟨"lexer.lsr",51,5,[]⟩ "E_INDEX_OUT_OF_RANGE" := by decide

example : irReady a 5 8 16777216 = true ∧
    (run irProgram 400 (irConfig a 5 8 16777216)).outcome =
      .guardFailure ⟨"lexer.lsr",54,29,[]⟩ "E_OVERFLOW" ∧
    (run irProgram 400 (irConfig a 5 8 16777216)).config.state.initialized 0 = true ∧
    (run irProgram 400 (irConfig a 5 8 16777216)).config.state.initialized 11 = true ∧
    (run irProgram 400 (irConfig a 5 8 16777216)).config.state.initialized 12 = false ∧
    (run irProgram 400 (irConfig a 5 8 16777216)).config.state.mem 0 = 5 ∧
    (run irProgram 400 (irConfig a 5 8 16777216)).config.state.mem 4 = 8 := by decide

end S6.Tests
