import STune.Run
import STune.Endpoint

/-!
[inferred] Frozen four-row cut. Every row concludes a property of the same
fixed source-PC projection. No target correctness property is a Run premise.
Row lanes own only STune/Split/<Row>/; this file and Assembly are immutable.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — independent control, safety, memory and value obligations for actual execution.
-/
namespace STune.Split
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine

/-- Actual target locations, selected branches, mapped calls and host return. -/
def ControlRow : Prop := ∀ run : Run,
  Word.Located tunedImage run.tuned run.target ∧
  run.targetFinal.machine.pc = run.target.entry.machine.x 30

/-- Every target load/store has permission, no wrap and initialized reads. -/
def SafetyRow : Prop := ∀ run : Run, Word.Safe run.tuned run.target

/-- Complete token/refusal bytes and initialized ghosts agree at completion. -/
def MemoryRow : Prop := ∀ run : Run,
  Endpoint.OutputMemory run.a run.sourceFinal run.targetFinal

/-- Returned counts and scalar callee saves agree; target restores its link. -/
def ValuesRow : Prop := ∀ run : Run,
  (∀ r : Fin 31, r.val ∈ [0,1,2] → run.sourceFinal.machine.x r = run.targetFinal.machine.x r) ∧
  (∀ r : Fin 31, 19 ≤ r.val → r.val < 29 → run.sourceFinal.machine.x r = run.targetFinal.machine.x r) ∧
  run.targetFinal.machine.x 30 = run.target.entry.machine.x 30

end STune.Split
