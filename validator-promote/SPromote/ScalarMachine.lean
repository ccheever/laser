import SPromote.WordView
import SPromote.Transfer

/-!
[inferred] Concrete eight-byte private operations implement the symbolic
location copies consumed by the demand and frame-switch theorems. A dead load
or spill result need not be equal; its physical write must still be safe.
-- @ref LLP 0002.003#118-s4-the-route — connect shared copy semantics to actual scalar instructions.
-/
namespace SPromote.ScalarMachine
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement

def slotName (index : Fin words) : Nat := 100000+8*index.val

theorem load_view (base : Addr) (state : Arm64.State) (destination : Fin 31)
    (index : Fin words) (frameBase : state.x 6 = base) :
    WordView.view words base (Arm64.exec
      (.memory true .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*index.val)))) state) =
      copy destination.val (slotName index) (WordView.view words base state) := by
  rw [show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,Recipe.load_offset _ _ _ _ _ (by decide)]
  simp only [Arm64.Size.bytes,BitVec.setWidth_eq,frameBase,WordView.pc,WordView.write_register]
  simp only [copy,slotName,WordView.slot]

theorem store_view (base : Addr) (state : Arm64.State) (input : Fin 31)
    (index : Fin words) (frameBase : state.x 6 = base)
    (nowrap : base.toNat+8*words ≤ 2^64) :
    WordView.view words base (Arm64.exec
      (.memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*index.val)))) state) =
      copy (slotName index) input.val (WordView.view words base state) := by
  rw [show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,Recipe.store_offset _ _ _ _ _ (by decide)]
  simp only [Arm64.Size.bytes,BitVec.setWidth_eq,frameBase,WordView.pc]
  change WordView.view words base {state with mem := (state.mem.writeLE
    (base+BitVec.ofNat 64 (8*index.val)) 8 (state.x input))} = _
  rw [WordView.write_slot words base state nowrap index]
  simp only [copy,slotName,WordView.register]

theorem move_view (base : Addr) (state : Arm64.State) (destination input : Fin 31) :
    WordView.view words base (Arm64.exec (Recipe.move destination input) state) =
      copy destination.val input.val (WordView.view words base state) := by
  rw [Recipe.move_correct,WordView.pc,WordView.write_register]
  simp only [copy,WordView.register]

theorem promoted_load (base : Addr) (source target : Arm64.State)
    (plan : Nat → Nat) (before after : List Nat)
    (destination allocated : Fin 31) (index : Fin words)
    (frameBase : source.x 6 = base)
    (registerPlan : plan destination.val = destination.val)
    (slotPlan : plan (slotName index) = allocated.val)
    (related : Related plan before (WordView.view words base source) (WordView.view words base target))
    (carried : ∀ q ∈ after, q ≠ destination.val → q ∈ before)
    (safe : WriteSafe plan destination.val after)
    (needed : destination.val ∈ after → slotName index ∈ before) :
    Related plan after
      (WordView.view words base (Arm64.exec (.memory true .x (Recipe.reg destination) 6
        (.offset (BitVec.ofNat 64 (8*index.val)))) source))
      (WordView.view words base (Arm64.exec (Recipe.move destination allocated) target)) := by
  rw [load_view base source destination index frameBase,move_view]
  have result := Transfer.copy_demand plan before after _ _ destination.val (slotName index)
    related carried safe needed
  simpa only [registerPlan,slotPlan] using result

theorem promoted_store (base : Addr) (source target : Arm64.State)
    (plan : Nat → Nat) (before after : List Nat)
    (input allocated : Fin 31) (index : Fin words)
    (frameBase : source.x 6 = base) (nowrap : base.toNat+8*words ≤ 2^64)
    (registerPlan : plan input.val = input.val)
    (slotPlan : plan (slotName index) = allocated.val)
    (related : Related plan before (WordView.view words base source) (WordView.view words base target))
    (carried : ∀ q ∈ after, q ≠ slotName index → q ∈ before)
    (safe : WriteSafe plan (slotName index) after)
    (needed : slotName index ∈ after → input.val ∈ before) :
    Related plan after
      (WordView.view words base (Arm64.exec (.memory false .x (Recipe.reg input) 6
        (.offset (BitVec.ofNat 64 (8*index.val)))) source))
      (WordView.view words base (Arm64.exec (Recipe.move allocated input) target)) := by
  rw [store_view base source input index frameBase nowrap,move_view]
  have result := Transfer.copy_demand plan before after _ _ (slotName index) input.val
    related carried safe needed
  simpa only [registerPlan,slotPlan] using result

#print axioms promoted_load
#print axioms promoted_store
end SPromote.ScalarMachine
