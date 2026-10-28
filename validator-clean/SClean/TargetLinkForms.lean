import SClean.LinkForms

/-!
[inferred] A retained target saved-LR instruction can arise only from the
source saved-LR case of the checked forms. The ordinary target alternative
explicitly forbids LR copies, so its scalar and origin domains remain disjoint.
-- @ref LLP 0002.003#34-producers — reuse the existing form checker to classify target link copies.
-/
namespace SClean.TargetLinkForms
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Links.proposal Position.source Position.target Position.point Position.kept

theorem ordinary (load : Bool) (offset : Addr) : Links.ordinary (.memory load .x 30 6 (.offset offset)) = false := rfl

theorem target (index : Nat) (load : Bool) (offset : Addr) (retained : Position.kept index = true)
    (actual : Position.target (Position.point index) = .memory load .x 30 6 (.offset offset))
    (checked : Links.forms index = true) : offset.toNat ∈ Links.proposal.links := by
  unfold Links.forms at checked
  rw [retained,actual] at checked
  split at checked
  · simp only [Bool.true_and] at checked
    contradiction
  · rename_i sourceLoad sourceOffset sourceEq
    simp only [Bool.true_and,Bool.and_eq_true,decide_eq_true_eq,List.contains_iff_mem] at checked
    have same : (.memory load .x 30 6 (.offset offset) : Instr) = .memory sourceLoad .x 30 6 (.offset sourceOffset) := by
      rw [←sourceEq]
      exact checked.1.1
    have addresses : offset = sourceOffset := by cases same; rfl
    rw [addresses]
    exact checked.1.2
  · simp only [Bool.not_true,Bool.false_or,ordinary,Bool.and_false] at checked
    contradiction

#print axioms target
end SClean.TargetLinkForms
