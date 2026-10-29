import SClean.FormLogic
import SClean.Split.Values.Form

/-!
[inferred] The checked saved-link forms distinguish calls, genuine LR copies,
and ordinary data operations before assigning any actual machine meaning.
-- @ref LLP 0002.003#34-producers — keep the scalar and saved-link origin cases disjoint.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem form_parts (source target : Instr) (kept : Bool) (links : List Nat)
    (checked : FormLogic.check source target kept links = true) :
    (∃ offset, source = .branch true offset) ∨
    (∃ load offset, source = .memory load .x 30 6 (.offset offset) ∧ kept = true ∧
      target = source ∧ offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904) ∨
    (Links.ordinary source = true ∧ (kept = true → Links.ordinary target = true)) := by
  unfold FormLogic.check at checked
  split at checked
  · rename_i offset
    exact Or.inl ⟨offset,rfl⟩
  · rename_i load offset
    simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
    exact Or.inr (Or.inl ⟨load,offset,rfl,checked.1.1.1,checked.1.1.2,checked.2⟩)
  · simp only [Bool.and_eq_true] at checked
    refine Or.inr (Or.inr ⟨checked.1,?_⟩)
    intro retained
    simpa only [retained,Bool.not_true,Bool.false_or] using checked.2

#print axioms form_parts
end SClean.Split.Values
