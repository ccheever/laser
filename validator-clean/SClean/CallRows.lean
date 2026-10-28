import SClean.ControlRows
import SClean.PoolValues

/-!
[inferred] Calls create distinct fresh LR names for source and target PCs.
All other demanded values are carried, and fixed pool meanings survive the
fresh environment extension. Return matching remains the origin certificate's
separate job.
-- @ref LLP 0002.003#34-producers — interpret actual relocated calls under two-sided liveness.
-/
namespace SClean.CallRows
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem interpret (sourceRow targetRow : Demand.Row) (values : Symbolic.Pair) (environment : Environment) (index : Nat)
    (stable : StepStability.Pair index values) (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (sourceOffset targetOffset : Addr)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.branch true sourceOffset))
    (targetEffects : DemandSound.CheckedEffects targetRow (.branch true targetOffset)) :
    ∃ nextEnvironment, JointRows.Related sourceRow.out targetRow.out
      ⟨Symbolic.update values.source 30 (Symbolic.atom 8 index 0),Symbolic.update values.target 30 (Symbolic.atom 9 index 0)⟩
      nextEnvironment frame (Arm64.exec (.branch true sourceOffset) source) (Arm64.exec (.branch true targetOffset) target) ∧
      ∀ sourcePool targetPool, PoolValues.Bases environment sourcePool targetPool → PoolValues.Bases nextEnvironment sourcePool targetPool := by
  let new : Environment := fun symbol => if symbol.kind = 8 then source.pc+4 else target.pc+4
  have sourceHolds := LoadInterpretation.preserve (fun q => q ∈ sourceRow.live ∨ q = 33) values.source environment index stable.1 frame source related.1 new
  have targetHolds := LoadInterpretation.preserve (fun q => q ∈ targetRow.live ∨ q = 33) values.target environment index stable.2 frame target related.2 new
  have sourceCarry := ControlRows.carried sourceRow (.branch true sourceOffset) sourceEffects (ControlRows.call_definitions sourceRow sourceOffset sourceEffects)
  have targetCarry := ControlRows.carried targetRow (.branch true targetOffset) targetEffects (ControlRows.call_definitions targetRow targetOffset targetEffects)
  refine ⟨Interpretation.extend environment index new,⟨?_,?_⟩,?_⟩
  · apply PartialAssignment.call (fun q => q ∈ sourceRow.live ∨ q = 33) (fun q => q ∈ sourceRow.out ∨ q = 33)
      values.source (Interpretation.extend environment index new) frame source sourceOffset (Symbolic.atom 8 index 0) sourceHolds ?_ ?_
    · intro q member _
      exact member.elim (fun present => Or.inl (sourceCarry q present)) Or.inr
    · rw [new_eval environment index new 8 0 (by decide)]
      rfl
  · apply PartialAssignment.call (fun q => q ∈ targetRow.live ∨ q = 33) (fun q => q ∈ targetRow.out ∨ q = 33)
      values.target (Interpretation.extend environment index new) frame target targetOffset (Symbolic.atom 9 index 0) targetHolds ?_ ?_
    · intro q member _
      exact member.elim (fun present => Or.inl (targetCarry q present)) Or.inr
    · rw [new_eval environment index new 9 0 (by decide)]
      rfl
  · intro sourcePool targetPool bases
    exact PoolValues.extend environment sourcePool targetPool index new bases

#print axioms interpret
end SClean.CallRows
