import STune.Split.Values.Prefixes
import STune.Split.Values.ScalarRows
import STune.Sound

/-!
[inferred] Literal site certificates expose constructor and control facts
without unfolding either image in the generic interpreter.
-- @ref LLP 0002.003#34-producers — connect concrete checked sites to the local semantic cases.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.selected Certificate.point Certificate.proposal

def RigidLinks (instruction : Instr) (next : Option Instr) : Prop :=
  ∀ load offset, instruction = .memory load .x 30 6 (.offset offset) → next = some instruction

theorem extra_forms (index : Nat) (instruction : Instr) (next : Option Instr)
    (actual : Certificate.source index = instruction) (selected : next = Certificate.selected index)
    (checked : extraSite index = true) :
    instructionForm instruction = true ∧
      (∀ candidate ∈ next.toList, instructionForm candidate = true) ∧ RigidLinks instruction next := by
  simp only [extraSite,Bool.and_eq_true] at checked
  refine ⟨?_,?_,?_⟩
  · rw [←actual]
    exact checked.1.1
  · intro candidate member
    rw [selected] at member
    exact List.all_eq_true.mp checked.1.2 candidate member
  · intro load offset saved
    have rigid := checked.2
    rw [actual,saved,←selected] at rigid
    have same := of_decide_eq_true rigid
    simpa only [saved] using same

theorem control_site (index : Nat) (bound : index < 6027) : Checker.control index = true := by
  have checked := Sound.checked index bound
  simp only [Checker.check,Bool.and_eq_true] at checked
  exact checked.1.1.1.1.1.1.1.2

theorem selected_some (index : Nat) (instruction : Instr)
    (selected : some instruction = Certificate.selected index) : Certificate.kept index = true := by
  cases kept : Certificate.kept index with
  | false => simp only [Certificate.selected,kept,Bool.false_eq_true,↓reduceIte] at selected; contradiction
  | true => rfl

theorem scalar_instruction_form (instruction : Instr) (values next : Nat → Term)
    (form : instructionForm instruction = true) (checked : Symbolic.scalar instruction values = some next) :
    scalarForm instruction = true := by
  obtain ⟨action,compiled⟩ := scalar_compiled instruction values next checked
  have eligible := SClean.Split.Memory.Cleanup.scalar_supported instruction values action compiled
  cases instruction <;> simp_all only [SPromote.PureSound.supported,instructionForm,Bool.false_eq_true]

theorem guard_control (instruction : Instr) (values : Nat → Term) (guard : Symbolic.Guard)
    (checked : Symbolic.guard instruction values = some guard) : SClean.RegisterControl.supported instruction = true := by
  cases instruction <;> simp only [Symbolic.guard] at checked <;> first | contradiction | rfl

#print axioms control_site
end STune.Split.Values
