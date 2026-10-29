import SClean.LinksSound
import SClean.FormLogic

/-!
[inferred] A direct saved-LR instruction is retained unchanged, and its slot
belongs to the separately checked origin domain. This makes scalar demand
exclusion usable without accepting a producer's label for the instruction.
-- @ref LLP 0002.003#34-producers — derive link-slot classification from actual typed source forms.
-/
namespace SClean.LinkForms
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Links.proposal Position.source Position.target Position.point Position.kept

theorem source (index : Nat) (load : Bool) (offset : Addr)
    (actual : Position.source index = .memory load .x 30 6 (.offset offset)) (checked : Links.forms index = true) :
    Position.kept index = true ∧ Position.target (Position.point index) = Position.source index ∧ offset.toNat ∈ Links.proposal.links := by
  rw [FormLogic.adapter,actual,FormLogic.memory] at checked
  simp only [Bool.and_eq_true,decide_eq_true_eq,List.contains_iff_mem] at checked
  exact ⟨checked.1.1.1,checked.1.1.2.trans actual.symm,checked.1.2⟩

theorem from_row (facts : Links.Facts) (row : Demand.Row) (checked : Links.rowCheck facts row = true) : Links.forms row.index = true := by
  simp only [Links.rowCheck,Bool.and_eq_true] at checked
  exact checked.1.1.2

#print axioms source
end SClean.LinkForms
