import SClean.ControlRows
import SClean.TargetEffects

/-!
[inferred] Independent source and target demand rows compose through actual
non-call control instructions. Removed comparisons execute no target step.
Branch selection, target shape and PC mapping remain separate checked inputs
to the complete simulation, rather than consequences of value preservation.
-- @ref LLP 0002.003#34-producers — compose two-sided live value semantics for retained and erased control rows.
-/
namespace SClean.JointControl
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem optional (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (instruction : Option Instr) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (target : Arm64.State)
    (holds : Represents (fun q => q ∈ targetRow.live ∨ q = 33) values environment frame target)
    (demand : TargetDemand.rowCheck sourceRow nextDemand targetRow instruction = true)
    (control : ∀ candidate ∈ instruction.toList, ControlRows.NonCall candidate) :
    Represents (fun q => q ∈ targetRow.out ∨ q = 33) values environment frame (JointInterpretation.optional instruction target) := by
  cases instruction with
  | none =>
    have carry := (TargetDemandSound.carried_none sourceRow nextDemand targetRow demand).2
    intro q member valid
    exact holds q (member.elim (fun present => Or.inl (carry q present)) Or.inr) valid
  | some instruction =>
    obtain ⟨effect,effects⟩ := TargetEffects.checked sourceRow nextDemand targetRow instruction demand
    exact ControlRows.noncall (TargetEffects.row sourceRow targetRow effect) instruction
      (control instruction (by simp)) values environment frame target effects holds

theorem carried (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (instruction : Instr) (next : Option Instr) (values : Symbolic.Pair)
    (environment : Environment) (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (sourceEffects : DemandSound.CheckedEffects sourceRow instruction)
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow next = true)
    (sourceControl : ControlRows.NonCall instruction)
    (targetControl : ∀ candidate ∈ next.toList, ControlRows.NonCall candidate) :
    JointRows.Related sourceRow.out targetRow.out values environment frame
      (Arm64.exec instruction source) (JointInterpretation.optional next target) :=
  ⟨ControlRows.noncall sourceRow instruction sourceControl values.source environment frame source sourceEffects related.1,
    optional sourceRow targetRow nextDemand next values.target environment frame target related.2 targetDemand targetControl⟩

theorem unchanged (index : Nat) (after : List Nat) (instruction : Instr) (next : Option Instr)
    (values result : Symbolic.Pair) (control : ControlRows.NonCall instruction)
    (checked : Symbolic.step index after instruction next values = some result) : result = values := by
  cases control
  all_goals
    change (if Symbolic.branchCheck index _ next values then some values else none) = some result at checked
    split at checked
    · exact (Option.some.inj checked).symm
    · contradiction

#print axioms optional
#print axioms carried
#print axioms unchanged
end SClean.JointControl
