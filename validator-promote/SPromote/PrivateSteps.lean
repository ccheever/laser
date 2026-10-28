import SPromote.CopyMachine

/-!
[inferred] The same copy law covers retained and promoted private homes.
A private store whose result is dead need not copy an equal source register;
all target writes still satisfy the checked interference obligation.
-- @ref LLP 0002.003#118-s4-the-route — instantiate demand-sensitive placement on actual private operations.
-/
namespace SPromote.PrivateSteps
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement

theorem copy_related (base : Addr) (words : Nat) (source target : Arm64.State)
    (plan : Nat → Nat) (before after : List Nat)
    (left right : CopyMachine.Copy words)
    (sourceBase : source.x 6 = base) (targetBase : target.x 6 = base)
    (nowrap : base.toNat+8*words ≤ 2^64)
    (destination : right.pair.1 = plan left.pair.1)
    (input : right.pair.2 = plan left.pair.2)
    (related : Related plan before (WordView.view words base source) (WordView.view words base target))
    (carried : ∀ q ∈ after, q ≠ left.pair.1 → q ∈ before)
    (safe : WriteSafe plan left.pair.1 after)
    (needed : left.pair.1 ∈ after → left.pair.2 ∈ before) :
    Related plan after
      (WordView.view words base (Arm64.exec left.instruction source))
      (WordView.view words base (Arm64.exec right.instruction target)) := by
  rw [CopyMachine.view_copy base words source left sourceBase nowrap,
    CopyMachine.view_copy base words target right targetBase nowrap,destination,input]
  exact Transfer.copy_demand plan before after _ _ left.pair.1 left.pair.2 related carried safe needed

theorem retained_load (base : Addr) (source target : Arm64.State)
    (plan : Nat → Nat) (before after : List Nat) (destination : Fin 31) (index : Fin words)
    (sourceBase : source.x 6 = base) (targetBase : target.x 6 = base)
    (nowrap : base.toNat+8*words ≤ 2^64)
    (registerPlan : plan destination.val = destination.val)
    (slotPlan : plan (ScalarMachine.slotName index) = ScalarMachine.slotName index)
    (related : Related plan before (WordView.view words base source) (WordView.view words base target))
    (carried : ∀ q ∈ after, q ≠ destination.val → q ∈ before)
    (safe : WriteSafe plan destination.val after)
    (needed : destination.val ∈ after → ScalarMachine.slotName index ∈ before) :
    Related plan after
      (WordView.view words base (Arm64.exec
        (.memory true .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*index.val)))) source))
      (WordView.view words base (Arm64.exec
        (.memory true .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*index.val)))) target)) :=
  copy_related base words source target plan before after (.load destination index) (.load destination index)
    sourceBase targetBase nowrap registerPlan.symm slotPlan.symm related carried safe needed

theorem retained_store (base : Addr) (source target : Arm64.State)
    (plan : Nat → Nat) (before after : List Nat) (input : Fin 31) (index : Fin words)
    (sourceBase : source.x 6 = base) (targetBase : target.x 6 = base)
    (nowrap : base.toNat+8*words ≤ 2^64)
    (registerPlan : plan input.val = input.val)
    (slotPlan : plan (ScalarMachine.slotName index) = ScalarMachine.slotName index)
    (related : Related plan before (WordView.view words base source) (WordView.view words base target))
    (carried : ∀ q ∈ after, q ≠ ScalarMachine.slotName index → q ∈ before)
    (safe : WriteSafe plan (ScalarMachine.slotName index) after)
    (needed : ScalarMachine.slotName index ∈ after → input.val ∈ before) :
    Related plan after
      (WordView.view words base (Arm64.exec
        (.memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*index.val)))) source))
      (WordView.view words base (Arm64.exec
        (.memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*index.val)))) target)) :=
  copy_related base words source target plan before after (.store input index) (.store input index)
    sourceBase targetBase nowrap slotPlan.symm registerPlan.symm related carried safe needed

#print axioms copy_related
#print axioms retained_load
#print axioms retained_store
end SPromote.PrivateSteps
