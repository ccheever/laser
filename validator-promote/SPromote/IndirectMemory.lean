import SPromote.MemoryMachine
import SPromote.ContextPure

/-!
[inferred] Indirect eight-byte accesses may name materialized borrowed cells.
Their stores update the same backing word on both machines; their loads use
live-word equality. The touched cell must be retained by the placement plan.
-- @ref LLP 0002.003#118-s4-the-route — account for unchanged inout accesses alongside promoted private cells.
-/
namespace SPromote.IndirectMemory
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem common_word_store (base : Addr) (words : Nat) (source target : Arm64.State)
    (plan : Nat → Nat) (live : List Nat) (index : Fin words) (value : Addr)
    (nowrap : base.toNat+8*words ≤ 2^64)
    (fixed : plan (ScalarMachine.slotName index) = ScalarMachine.slotName index)
    (safe : WriteSafe plan (ScalarMachine.slotName index) live)
    (related : Related plan live (WordView.view words base source) (WordView.view words base target)) :
    Related plan live
      (WordView.view words base {source with mem := source.mem.writeLE (base+BitVec.ofNat 64 (8*index.val)) 8 value})
      (WordView.view words base {target with mem := target.mem.writeLE (base+BitVec.ofNat 64 (8*index.val)) 8 value}) := by
  rw [WordView.write_slot words base source nowrap index value,
    WordView.write_slot words base target nowrap index value]
  change plan (100000+8*index.val) = 100000+8*index.val at fixed
  have result := Placement.write_sound plan live live _ _ (100000+8*index.val) value
    related (fun q member _ => member) safe
  simpa only [fixed] using result

theorem retained_safe (context : Nat) (index : Fin words)
    (fixed : Context.plan context (ScalarMachine.slotName index) = ScalarMachine.slotName index)
    (colors : ∀ q, Context.plan context q = q ∨ Context.plan context q < 31)
    (live : List Nat) : WriteSafe (Context.plan context) (ScalarMachine.slotName index) live := by
  intro q member different
  rw [fixed]
  rcases colors q with identity | physical
  · rw [identity]
    exact different
  · have large : 100000 ≤ ScalarMachine.slotName index := by simp [ScalarMachine.slotName]
    omega

theorem word_load (base : Addr) (words : Nat) (source target : Arm64.State)
    (plan : Nat → Nat) (before after : List Nat) (destination addressBase : Fin 31)
    (offset : Addr) (index : Fin words)
    (sourceAddress : source.x addressBase+offset = base+BitVec.ofNat 64 (8*index.val))
    (targetAddress : target.x addressBase+offset = base+BitVec.ofNat 64 (8*index.val))
    (fixedRegister : plan destination.val = destination.val)
    (fixedSlot : plan (ScalarMachine.slotName index) = ScalarMachine.slotName index)
    (related : Related plan before (WordView.view words base source) (WordView.view words base target))
    (carried : ∀ q ∈ after, q ≠ destination.val → q ∈ before)
    (safe : WriteSafe plan destination.val after)
    (needed : destination.val ∈ after → ScalarMachine.slotName index ∈ before) :
    Related plan after
      (WordView.view words base (Arm64.exec
        (.memory true .x (Recipe.reg destination) (Recipe.reg addressBase) (.offset offset)) source))
      (WordView.view words base (Arm64.exec
        (.memory true .x (Recipe.reg destination) (Recipe.reg addressBase) (.offset offset)) target)) := by
  apply MemoryMachine.scalar_load_related base words source target plan before after .x
    destination addressBase offset (by decide) fixedRegister related carried safe
  intro demanded
  rw [sourceAddress,targetAddress]
  have equal := related (ScalarMachine.slotName index) (needed demanded)
  rw [fixedSlot] at equal
  simpa only [ScalarMachine.slotName,WordView.slot,Arm64.Size.bytes] using equal

theorem word_store (base : Addr) (words : Nat) (source target : Arm64.State)
    (plan : Nat → Nat) (live : List Nat) (input addressBase : Fin 31)
    (offset : Addr) (index : Fin words)
    (sourceAddress : source.x addressBase+offset = base+BitVec.ofNat 64 (8*index.val))
    (targetAddress : target.x addressBase+offset = base+BitVec.ofNat 64 (8*index.val))
    (equal : source.x input = target.x input)
    (nowrap : base.toNat+8*words ≤ 2^64)
    (fixed : plan (ScalarMachine.slotName index) = ScalarMachine.slotName index)
    (safe : WriteSafe plan (ScalarMachine.slotName index) live)
    (related : Related plan live (WordView.view words base source) (WordView.view words base target)) :
    Related plan live
      (WordView.view words base (Arm64.exec
        (.memory false .x (Recipe.reg input) (Recipe.reg addressBase) (.offset offset)) source))
      (WordView.view words base (Arm64.exec
        (.memory false .x (Recipe.reg input) (Recipe.reg addressBase) (.offset offset)) target)) := by
  rw [Recipe.store_offset source .x input addressBase offset (by decide),
    Recipe.store_offset target .x input addressBase offset (by decide)]
  simp only [Arm64.Size.bytes,BitVec.setWidth_eq,WordView.pc,sourceAddress,targetAddress,equal]
  exact common_word_store base words source target plan live index _ nowrap fixed safe related

#print axioms common_word_store
#print axioms word_load
#print axioms word_store
end SPromote.IndirectMemory
