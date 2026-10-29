import SClean.BlockShapeSound
import SClean.PositionSound
import SClean.MappedControl

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] Typed consequences of the frozen position certificate. No control
predicate or machine-state fact is inferred from relocation alone.
-- @ref LLP 0002.003#34-producers — expose exact retained control shapes and bounded destinations.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal

theorem position_control (index : Nat) (bound : index < 8985) : Position.controlCheck index = true := by
  have checked := PositionSound.row_checked index bound
  simp only [Position.rowCheck,Bool.and_eq_true] at checked
  exact checked.2

theorem position_target_bound (index : Nat) (bound : index < 8985) (retained : Position.kept index = true) :
    Position.point index < 6027 := by
  have checked := PositionSound.row_checked index bound
  simp only [Position.rowCheck,Bool.and_eq_true] at checked
  simpa only [retained,Bool.not_true,Bool.false_or,decide_eq_true_eq] using checked.1.2

def rigidControl : Instr → Bool
  | .branch .. | .branchCond .. | .testBranch .. | .branchReg .. | .adr .. => true
  | _ => false

theorem rigid_shape (index : Nat) (bound : index < 8985) (instruction : Instr) (next : Option Instr)
    (source : Position.source index = instruction)
    (target : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (rigid : rigidControl instruction = true) :
    Position.kept index = true ∧ next = some (Position.relocate index instruction) := by
  have checked := position_control index bound
  unfold Position.controlCheck at checked
  rw [source] at checked
  have facts : Position.kept index = true ∧ Position.target (Position.point index) = Position.relocate index instruction := by
    cases instruction <;> simp only [rigidControl] at rigid <;> first
      | contradiction
      | simpa only [Bool.and_eq_true,decide_eq_true_eq] using checked
  exact ⟨facts.1,by rw [target,facts.1]; simp only [↓reduceIte,facts.2]⟩

theorem compare_shape (index : Nat) (bound : index < 8985) (width : Arm64.Width) (nonzero : Bool) (register : Reg) (offset : Addr)
    (next : Option Instr) (source : Position.source index = .compareBranch width nonzero register offset)
    (target : next = if Position.kept index then some (Position.target (Position.point index)) else none) :
    (Position.kept index = false ∧ next = none) ∨
      (Position.kept index = true ∧ (next = some (.compareBranch width nonzero register (Position.displacement index offset)) ∨
        next = some (.branch false (Position.displacement index offset)))) := by
  cases retained : Position.kept index with
  | false => exact Or.inl ⟨rfl,by simp only [target,retained,Bool.false_eq_true,↓reduceIte]⟩
  | true =>
    have checked := position_control index bound
    unfold Position.controlCheck at checked
    rw [source] at checked
    simp only [retained,Bool.not_true,Bool.false_or,Bool.or_eq_true,decide_eq_true_eq,Position.relocate] at checked
    refine Or.inr ⟨rfl,?_⟩
    rw [target,retained]
    simp only [↓reduceIte]
    exact checked.elim (fun same => Or.inl (congrArg some same)) (fun same => Or.inr (congrArg some same))

theorem valid_coordinate (context index : Nat) (checked : Demand.valid context index = true) :
    context < Demand.proposal.frames.size ∧ (Demand.frame context).entry ≤ index ∧
      index < (Demand.frame context).stop ∧ index < 8985 ∧
      (Demand.rowAt context index).context = context ∧ (Demand.rowAt context index).index = index := by
  simp only [Demand.valid,Bool.and_eq_true,decide_eq_true_eq] at checked
  have upper := Array.all_eq_true.mp BlockShapeSound.frame_code_bounds context checked.1.1.1.1
  have same : Demand.frame context = Demand.proposal.frames[context]'checked.1.1.1.1 := by
    simp only [Demand.frame,Array.getElem?_eq_getElem checked.1.1.1.1,Option.getD_some]
  rw [←same] at upper
  have stop : (Demand.frame context).stop ≤ 8985 := of_decide_eq_true upper
  exact ⟨checked.1.1.1.1,checked.1.1.1.2,checked.1.1.2,by omega,checked.1.2,checked.2⟩

theorem aligned_destination (index : Nat) (offset : Addr)
    (aligned : (BitVec.ofNat 64 (4*index)+offset).toNat%4 = 0) :
    (BitVec.ofNat 64 (4*index)+offset).toNat = 4*((BitVec.ofNat 64 (4*index)+offset).toNat/4) := by omega

#print axioms rigid_shape
end SClean.Split.Memory.Cleanup
