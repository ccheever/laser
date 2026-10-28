import SClean.RegisterControl
import SClean.JointInterpretation

/-!
[inferred] Joint control/ADR interpretation rules retain the actual PC-derived
LR and pool values. A caller must separately prove branch selection and code
placement; these rules assert data interpretation only.
-- @ref LLP 0002.003#34-producers — interpret both relocated address families in one joint valuation.
-/
namespace SClean.StepCases
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation JointInterpretation
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem register (tracked : Nat → Prop) (values : Symbolic.Pair) (environment : Environment) (frame : Addr)
    (source target : Arm64.State) (related : Related tracked values environment frame source target)
    (r : Fin 31) (member : tracked r.val) (checked : Symbolic.same (values.source r.val) (values.target r.val) = true) :
    source.x r = target.x r := by
  have valid : Interpretation.valid r.val = true := by simp [Interpretation.valid,SPromote.WordView.valid,r.isLt]
  have terms : values.source r.val = values.target r.val := of_decide_eq_true checked
  apply ValueInterpretation.register frame source target r
  rw [←related.1 r.val member valid,←related.2 r.val member valid,terms]

theorem control (tracked : Nat → Prop) (values : Symbolic.Pair) (environment : Environment) (frame : Addr)
    (source target : Arm64.State) (related : Related tracked values environment frame source target)
    (instruction : Instr) (next : Option Instr) (sourceControl : RegisterControl.supported instruction = true)
    (targetControl : ∀ candidate ∈ next.toList, RegisterControl.supported candidate = true) :
    Related tracked values environment frame (Arm64.exec instruction source) (JointInterpretation.optional next target) := by
  refine ⟨RegisterControl.represents tracked values.source environment frame source instruction sourceControl related.1,?_⟩
  cases next with
  | none => exact related.2
  | some instruction => exact RegisterControl.represents tracked values.target environment frame target instruction (targetControl instruction (by simp)) related.2

theorem calls (tracked : Nat → Prop) (values : Symbolic.Pair) (environment : Environment) (index : Nat)
    (stableSource : Stability.Values index values.source) (stableTarget : Stability.Values index values.target)
    (frame : Addr) (source target : Arm64.State) (related : Related tracked values environment frame source target)
    (sourceOffset targetOffset : Addr) :
    ∃ nextEnvironment, Related tracked
      ⟨Symbolic.update values.source 30 (Symbolic.atom 8 index 0),Symbolic.update values.target 30 (Symbolic.atom 9 index 0)⟩
      nextEnvironment frame (Arm64.exec (.branch true sourceOffset) source) (Arm64.exec (.branch true targetOffset) target) := by
  let new : Environment := fun symbol => if symbol.kind = 8 then source.pc+4 else target.pc+4
  have sourceHolds := LoadInterpretation.preserve tracked values.source environment index stableSource frame source related.1 new
  have targetHolds := LoadInterpretation.preserve tracked values.target environment index stableTarget frame target related.2 new
  refine ⟨extend environment index new,?_,?_⟩
  · apply AssignmentInterpretation.call tracked values.source (extend environment index new) frame source sourceOffset (Symbolic.atom 8 index 0) sourceHolds
    rw [new_eval environment index new 8 0 (by decide)]
    rfl
  · apply AssignmentInterpretation.call tracked values.target (extend environment index new) frame target targetOffset (Symbolic.atom 9 index 0) targetHolds
    rw [new_eval environment index new 9 0 (by decide)]
    rfl

theorem pools (tracked : Nat → Prop) (values : Symbolic.Pair) (environment : Environment) (frame : Addr)
    (source target : Arm64.State) (related : Related tracked values environment frame source target)
    (destination : Fin 31) (sourceOffset targetOffset : Addr)
    (sourcePool : environment ⟨3,0,0⟩ = source.pc+sourceOffset)
    (targetPool : environment ⟨4,0,0⟩ = target.pc+targetOffset) :
    Related tracked
      ⟨Symbolic.update values.source destination.val (Symbolic.atom 3 0 0),Symbolic.update values.target destination.val (Symbolic.atom 4 0 0)⟩
      environment frame (Arm64.exec (.adr false (Recipe.reg destination) sourceOffset) source)
        (Arm64.exec (.adr false (Recipe.reg destination) targetOffset) target) :=
  ⟨AssignmentInterpretation.adr tracked values.source environment frame source destination sourceOffset _ related.1 sourcePool,
    AssignmentInterpretation.adr tracked values.target environment frame target destination targetOffset _ related.2 targetPool⟩

#print axioms register
#print axioms control
#print axioms calls
#print axioms pools
end SClean.StepCases
