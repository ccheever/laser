import SClean.Split.Control.ControlShape
import SClean.Split.Control.Routes
import SClean.MappedControl

/-!
[inferred] Extract the exact retained control words and compare-branch
alternatives. These syntactic facts are consumed together with actual
predicate equalities, never as a substitute for branch selection.
-- @ref LLP 0002.003#34-producers — connect literal relocation to the optional instruction used by the fixed projection.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept SPromote.Target.bundle bundle

theorem control_checked (index : Nat) (bound : index < 8985) : Position.controlCheck index = true := by
  have checked := PositionSound.row_checked index bound
  simp only [Position.rowCheck,Bool.and_eq_true] at checked
  exact checked.2

theorem selected_branch (index : Nat) (bound : index < 8985) (link : Bool) (offset : Addr)
    (source : Position.source index = .branch link offset) :
    Position.kept index = true ∧ selected index = some (.branch link (Position.displacement index offset)) := by
  have checked := control_checked index bound
  unfold Position.controlCheck at checked
  rw [source] at checked
  dsimp only [Position.relocate] at checked
  simp only [Bool.and_eq_true] at checked
  have actual := of_decide_eq_true checked.2
  exact ⟨checked.1,by simp only [selected,checked.1,↓reduceIte,actual]⟩

theorem selected_condition (index : Nat) (bound : index < 8985) (condition : BitVec 4) (offset : Addr)
    (source : Position.source index = .branchCond condition offset) :
    Position.kept index = true ∧ selected index = some (.branchCond condition (Position.displacement index offset)) := by
  have checked := control_checked index bound
  unfold Position.controlCheck at checked
  rw [source] at checked
  dsimp only [Position.relocate] at checked
  simp only [Bool.and_eq_true] at checked
  have actual := of_decide_eq_true checked.2
  exact ⟨checked.1,by simp only [selected,checked.1,↓reduceIte,actual]⟩

theorem selected_test (index : Nat) (bound : index < 8985) (nonzero : Bool) (register : Arm64.Reg) (bit : Nat) (offset : Addr)
    (source : Position.source index = .testBranch nonzero register bit offset) :
    Position.kept index = true ∧ selected index = some (.testBranch nonzero register bit (Position.displacement index offset)) := by
  have checked := control_checked index bound
  unfold Position.controlCheck at checked
  rw [source] at checked
  dsimp only [Position.relocate] at checked
  simp only [Bool.and_eq_true] at checked
  have actual := of_decide_eq_true checked.2
  exact ⟨checked.1,by simp only [selected,checked.1,↓reduceIte,actual]⟩

theorem selected_return (index : Nat) (bound : index < 8985) (register : Arm64.Reg) (returned : Bool)
    (source : Position.source index = .branchReg register returned) :
    selected index = some (.branchReg register returned) := by
  have checked := control_checked index bound
  unfold Position.controlCheck at checked
  rw [source] at checked
  dsimp only [Position.relocate] at checked
  simp only [Bool.and_eq_true] at checked
  have actual := of_decide_eq_true checked.2
  simp only [selected,checked.1,↓reduceIte,actual]

theorem selected_compare (index : Nat) (bound : index < 8985) (width : Arm64.Width) (nonzero : Bool)
    (register : Arm64.Reg) (offset : Addr) (source : Position.source index = .compareBranch width nonzero register offset) :
    selected index = none ∨
      selected index = some (.compareBranch width nonzero register (Position.displacement index offset)) ∨
      selected index = some (.branch false (Position.displacement index offset)) := by
  have checked := control_checked index bound
  unfold Position.controlCheck at checked
  rw [source] at checked
  dsimp only [Position.relocate] at checked
  by_cases kept : Position.kept index = true
  · simp only [kept,Bool.not_true,Bool.false_or] at checked
    simp only [Bool.or_eq_true] at checked
    rcases checked with retained | branch
    · have retained := of_decide_eq_true retained
      exact Or.inr (Or.inl (by simp only [selected,kept,↓reduceIte,retained]))
    · have branch := of_decide_eq_true branch
      exact Or.inr (Or.inr (by simp only [selected,kept,↓reduceIte,branch]))
  · have removed := Bool.eq_false_iff.mpr kept
    exact Or.inl (by simp only [selected,removed,Bool.false_eq_true,↓reduceIte])

theorem kept_of_selected (index : Nat) (instruction : Arm64.Instr)
    (next : selected index = some instruction) : Position.kept index = true := by
  unfold selected at next
  split at next
  · assumption
  · contradiction

theorem removed_of_selected (index : Nat) (next : selected index = none) : Position.kept index = false := by
  unfold selected at next
  split at next
  · contradiction
  · exact Bool.eq_false_iff.mpr (by assumption)

theorem compare_shape (index : Nat) (bound : index < 8985) (width : Arm64.Width) (nonzero : Bool)
    (register : Arm64.Reg) (offset : Addr) (source : Position.source index = .compareBranch width nonzero register offset) :
    index+1 < 8985 ∧ destinationCheck index offset = true ∧ register.toNat < 30 := by
  have shape := control_shape index bound
  unfold controlShape at shape
  rw [source] at shape
  simpa only [Bool.and_eq_true,decide_eq_true_eq,and_assoc] using shape

theorem test_shape (index : Nat) (bound : index < 8985) (nonzero : Bool)
    (register : Arm64.Reg) (bit : Nat) (offset : Addr) (source : Position.source index = .testBranch nonzero register bit offset) :
    index+1 < 8985 ∧ destinationCheck index offset = true ∧ register.toNat < 30 := by
  have shape := control_shape index bound
  unfold controlShape at shape
  rw [source] at shape
  simpa only [Bool.and_eq_true,decide_eq_true_eq,and_assoc] using shape

theorem branch_shape (index : Nat) (bound : index < 8985) (link : Bool) (offset : Addr)
    (source : Position.source index = .branch link offset) : index+1 < 8985 ∧ destinationCheck index offset = true := by
  have shape := control_shape index bound
  unfold controlShape at shape
  rw [source] at shape
  simpa only [Bool.and_eq_true,decide_eq_true_eq] using shape

theorem condition_shape (index : Nat) (bound : index < 8985) (condition : BitVec 4) (offset : Addr)
    (source : Position.source index = .branchCond condition offset) : index+1 < 8985 ∧ destinationCheck index offset = true := by
  have shape := control_shape index bound
  unfold controlShape at shape
  rw [source] at shape
  simpa only [Bool.and_eq_true,decide_eq_true_eq] using shape

#print axioms selected_compare
end SClean.Split.Control
