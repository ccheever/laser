import SClean.Split.Memory.Trace
import SClean.ReservedRows

/-!
[inferred] The placed images already prove frame-base preservation for all
their instructions. Apply that fact to the fixed projection without assuming
that the target execution is located or safe.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — isolate the remaining ordinary-store operands from the completed byte induction.
-/
namespace SClean.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def CommonOperands (instruction : Arm64.Instr) (source target : FragmentV1Machine.State) : Prop :=
  ∀ (size : Arm64.Size) (input base : Fin 31) (offset : Addr),
    instruction = .memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset) →
    base.val ≠ 6 →
    source.machine.x base = target.machine.x base ∧
      source.machine.x input = target.machine.x input

def CommonPath : List Arm64.Instr → FragmentV1Machine.State →
    FragmentV1Machine.State → Prop
  | [],_,_ => True
  | instruction::rest,source,target =>
    CommonOperands instruction source target ∧
      CommonPath rest (Word.exec instruction source)
        (optionalExec (projectedAt (sourceIndex source)) target)

theorem projected_base (index : Nat) (bound : index < 8985) (target : FragmentV1Machine.State) :
    (optionalExec (projectedAt index) target).machine.x 6 = target.machine.x 6 := by
  by_cases retained : Position.kept index = true
  · have checked := PositionSound.row_checked index bound
    simp only [Position.rowCheck,Bool.and_eq_true] at checked
    have targetBound : Position.point index < 6027 := by
      simpa only [retained,Bool.not_true,Bool.false_or,decide_eq_true_eq] using checked.1.2
    simpa only [projectedAt,retained,↓reduceIte,optionalExec,Word.exec] using
      (ReservedRows.target (Position.point index) targetBound target.machine).2.1
  · simp only [projectedAt,retained,Bool.false_eq_true,↓reduceIte,optionalExec]

theorem operands_of_common (a : EntryInput) (instructions : List Arm64.Instr)
    (source target : FragmentV1Machine.State)
    (located : Word.Located SPromote.promotedImage instructions source)
    (sourceBase : source.machine.x 6 = a.frames) (targetBase : target.machine.x 6 = a.frames)
    (common : CommonPath instructions source target) : OperandPath a instructions source target := by
  induction instructions generalizing source target with
  | nil => trivial
  | cons instruction rest ih =>
    have position := located_source source instruction located.1
    have sourceStep : (Word.exec instruction source).machine.x 6 = a.frames := by
      rw [position.2]
      exact (ReservedRows.source (sourceIndex source) position.1 source.machine).2.1.trans sourceBase
    have targetStep : (optionalExec (projectedAt (sourceIndex source)) target).machine.x 6 = a.frames :=
      (projected_base (sourceIndex source) position.1 target).trans targetBase
    exact ⟨⟨sourceBase,targetBase,common.1⟩,ih _ _ located.2 sourceStep targetStep common.2⟩

theorem run_operands (run : Run)
    (common : CommonPath run.instructions (ReferenceEntry.state run.a run.base run.target) run.target) :
    OperandPath run.a run.instructions (ReferenceEntry.state run.a run.base run.target) run.target := by
  have targetBase : run.target.machine.x 6 = run.a.frames := run.machine.2.2.2.2.2.2.2.2
  exact operands_of_common run.a run.instructions _ _ run.located targetBase targetBase common

#print axioms operands_of_common
end SClean.Split.Memory
