import SClean.FormLogic
import SClean.LinkForms

/-!
[inferred] Extract the direct-link and ordinary-instruction cases without
unfolding either image in a generic instruction proof.
-- @ref LLP 0002.003#34-producers — consume checked link forms on both sides of ordinary row interpretation.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Links.proposal Position.source Position.target Position.point Position.kept

theorem target_link_slot (source target : Arm64.Instr) (kept : Bool) (links : List Nat)
    (checked : FormLogic.check source target kept links = true) (retained : kept = true)
    (load : Bool) (offset : Addr) (actual : target = .memory load .x 30 6 (.offset offset)) :
    offset.toNat ∈ links := by
  unfold FormLogic.check at checked
  split at checked
  · rw [actual] at checked
    rw [retained] at checked
    have impossible : false = true := checked
    contradiction
  · rename_i sourceLoad sourceOffset
    simp only [Bool.and_eq_true] at checked
    have same := of_decide_eq_true checked.1.1.2
    have member := List.contains_iff_mem.mp checked.1.2
    rw [actual] at same
    cases same
    exact member
  · simp only [retained,Bool.not_true,Bool.false_or,Bool.and_eq_true] at checked
    rw [actual] at checked
    have impossible : false = true := checked.2
    contradiction

theorem ordinary_forms (source target : Arm64.Instr) (kept : Bool) (links : List Nat)
    (checked : FormLogic.check source target kept links = true)
    (notCall : ∀ offset, source ≠ .branch true offset)
    (notLink : ∀ load offset, source ≠ .memory load .x 30 6 (.offset offset)) :
    Links.ordinary source = true ∧ (kept = true → Links.ordinary target = true) := by
  unfold FormLogic.check at checked
  split at checked
  · rename_i offset
    exact False.elim (notCall offset rfl)
  · rename_i load offset
    exact False.elim (notLink load offset rfl)
  · simp only [Bool.and_eq_true] at checked
    refine ⟨checked.1,?_⟩
    intro retained
    simpa only [retained,Bool.not_true,Bool.false_or] using checked.2

theorem target_direct_link (index : Nat) (checked : Links.forms index = true)
    (retained : Position.kept index = true) (load : Bool) (offset : Addr)
    (actual : Position.target (Position.point index) = .memory load .x 30 6 (.offset offset)) :
    offset.toNat ∈ Links.proposal.links := by
  rw [FormLogic.adapter] at checked
  exact target_link_slot _ _ _ _ checked retained load offset actual

#print axioms target_direct_link
end SClean.Split.Control
