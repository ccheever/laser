import S4Homes.R3.TestSupport.Certificate
import Validator.Lower.FragmentV1.Simulation.Statements.BranchResolution

/-!
[observed] Transport of S3 `Simulation/Statements/BranchResolution.lean`.
ExpressionCorrect is assumed; S4 DataRel transport retains suspended spill initialization.
-- @ref LLP 0002.003#118-s4-the-route — preserve configured tests and exact control destinations.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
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

theorem relative_target (base : Addr) (start destination : Nat) :
    base + BitVec.ofNat 64 start + BitVec.ofInt 64 ((destination : Int) - start) =
      base + BitVec.ofNat 64 destination := by
  simp only [Int.sub_eq_add_neg, BitVec.ofInt_add, BitVec.ofInt_neg, BitVec.ofInt_natCast]
  rw [BitVec.add_comm (BitVec.ofNat 64 destination) (-BitVec.ofNat 64 start)]
  rw [BitVec.add_assoc base, ← BitVec.add_assoc (BitVec.ofNat 64 start), BitVec.add_right_neg, BitVec.zero_add]

#print axioms branch_at
#print axioms compareBranch_at
#print axioms relative_target
end Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
