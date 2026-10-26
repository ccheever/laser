import S4Homes.Recipe.QRet.RowStream
import Validator.Lower.FragmentV1.Simulation.Statements.BranchResolution

/-!
[observed] S3 branch-location derivations for the actual configured stream.
-- @ref LLP 0002.003#118-s4-the-route — locate each configured loop control word.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok relative_target)
set_option backward.isDefEq.respectTransparency false

theorem itemBytes_append (before after : List Item) : itemBytes (before++after) = itemBytes before + itemBytes after := by
  induction before with
  | nil => simp [itemBytes]
  | cons item before ih => cases item <;> simp [itemBytes, ih, Nat.add_assoc]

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

theorem compareBranch_at {image : Image} (stream : Stream image) (before after : List Item)
    (width : Arm64.Width) (nonzero : Bool) (reg : Arm64.Reg) (target : Label) (destination : Nat)
    (items : stream.symbolic.items = before ++ .compareBranch width nonzero reg target :: after)
    (lookup : stream.labels.get? target = some destination) :
    ∃ index, itemBytes before = 4*index ∧
      image.intentions[index]? = some (.compareBranch width nonzero reg (BitVec.ofInt 64 ((destination : Int) - itemBytes before))) := by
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
  have restShape : rest = .compareBranch width nonzero reg (BitVec.ofInt 64 ((destination : Int) - itemBytes before)) :: last :=
    (Except.ok.inj restEq).symm
  refine ⟨first.length, firstLength, ?_⟩
  rw [full, restShape]
  simp


#print axioms compareBranch_at
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
