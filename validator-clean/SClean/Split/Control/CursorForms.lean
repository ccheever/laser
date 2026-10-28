import SClean.Split.Control.CursorFacts
import SClean.Split.Control.LinkForms
import SClean.InstructionRows

/-!
[inferred] Obtain both sides' semantic form premises from the checked literal
row. A retained direct saved-LR word has its own checked slot.
-- @ref LLP 0002.003#34-producers — connect ordinary row side conditions to the exact selected target word.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem selected_candidate (index : Nat) (candidate : Arm64.Instr) (member : candidate ∈ (selected index).toList) :
    Position.kept index = true ∧ candidate = Position.target (Position.point index) := by
  unfold selected at member
  split at member
  · rename_i kept
    exact ⟨kept,List.mem_singleton.mp member⟩
  · cases member

theorem Cursor.source_pure (cursor : Cursor) : PureForms.check (Position.source cursor.index) = true :=
  InstructionRows.source_form cursor.index cursor.bounds.2.2

theorem Cursor.target_pure (cursor : Cursor) :
    ∀ candidate ∈ (selected cursor.index).toList, PureForms.check candidate = true := by
  intro candidate member
  obtain ⟨kept,rfl⟩ := selected_candidate cursor.index candidate member
  exact InstructionRows.target_form cursor.index cursor.bounds.2.2 kept

theorem Cursor.source_links (cursor : Cursor) :
    ∀ load offset, Position.source cursor.index = .memory load .x 30 6 (.offset offset) → offset.toNat ∈ Links.proposal.links := by
  intro load offset actual
  exact (SClean.LinkForms.source cursor.index load offset actual cursor.link_forms).2.2

theorem Cursor.target_links (cursor : Cursor) :
    ∀ candidate ∈ (selected cursor.index).toList, ∀ load offset,
      candidate = .memory load .x 30 6 (.offset offset) → offset.toNat ∈ Links.proposal.links := by
  intro candidate member load offset actual
  obtain ⟨kept,same⟩ := selected_candidate cursor.index candidate member
  exact target_direct_link cursor.index cursor.link_forms kept load offset (same.symm.trans actual)

theorem Cursor.ordinary_forms (cursor : Cursor)
    (notCall : ∀ offset, Position.source cursor.index ≠ .branch true offset)
    (notLink : ∀ load offset, Position.source cursor.index ≠ .memory load .x 30 6 (.offset offset)) :
    Links.ordinary (Position.source cursor.index) = true ∧
      ∀ candidate ∈ (selected cursor.index).toList, Links.ordinary candidate = true := by
  have checked := cursor.link_forms
  rw [FormLogic.adapter] at checked
  have forms := SClean.Split.Control.ordinary_forms _ _ _ _ checked notCall notLink
  refine ⟨forms.1,?_⟩
  intro candidate member
  obtain ⟨kept,rfl⟩ := selected_candidate cursor.index candidate member
  exact forms.2 kept

#print axioms Cursor.target_links
end SClean.Split.Control
