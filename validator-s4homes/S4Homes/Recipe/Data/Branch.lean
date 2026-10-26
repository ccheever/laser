import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Resolver

/-!
[observed] Syntax port of `S4Homes/R3/Data/Branch.lean` to the atomic recipe builder.

[inferred] A symbolic branch in a resolved stream supplies its actual image
instruction and relative target. No branch-execution oracle is assumed.
-- @ref LLP 0002.003#34-producers — resolve actual symbolic control edges into intention membership.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem branch_at {image : Image} (stream : Stream image) (before after : List Encode.Item)
    (target : Encode.Label) (destination : Nat)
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


end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
