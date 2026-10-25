import Validator.Lower.FragmentV1.Simulation.Statements.BranchResolution
import S4Homes.R3.Control.Stream

/-!
[observed] Adapted from S3 Simulation.Statements builder proofs, using the
configured S4 recipes and executable allocator item representation.
-- @ref LLP 0002.003#118-s4-the-route — reuse control structure while changing home recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements
set_option backward.isDefEq.respectTransparency false

theorem branch_at {image : Image} (stream : Stream image) (before after : List Item)
    (target : Label) (destination : Nat)
    (items : stream.symbolic.items = before ++ .branch false target :: after)
    (lookup : stream.labels.get? target = some destination) :
    ∃ index, itemBytes before = 4*index ∧
      image.intentions[index]? = some (.branch false (BitVec.ofInt 64 ((destination : Int) - itemBytes before))) := by
  have relative : relativeLabel stream.labels (itemBytes before) target =
      .ok (BitVec.ofInt 64 ((destination : Int) - itemBytes before)) := by
    simp only [relativeLabel, labelOffset, lookup, requireSome]
    rfl
  have resolved := stream.instructions
  rw [items] at resolved
  obtain ⟨first, rest, firstRun, restRun, full⟩ := resolveItems_split resolved
  have firstLength := resolveItems_length before 0 stream.labels stream.allLabels first firstRun
  simp only [Nat.zero_add] at restRun
  rw [resolveItems, resolveItem] at restRun
  simp only [relative, bind, Except.bind, pure, Except.pure] at restRun
  obtain ⟨last, _, restEq⟩ := (bind_ok _ _ _).mp restRun
  have restShape : rest = .branch false (BitVec.ofInt 64 ((destination : Int) - itemBytes before)) :: last :=
    (Except.ok.inj restEq).symm
  refine ⟨first.length, firstLength, ?_⟩
  rw [full, restShape]
  simp

end Validator.Lower.FragmentV1.S4Homes.R3.Control
