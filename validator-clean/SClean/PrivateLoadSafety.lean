import SClean.Boundary

/-!
[inferred] An unchanged bounded private word load is safe in the target from
source load safety and frame-initialization equality. The target permission
uses its actual canonical frame region, not a producer-supplied region label.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport real private-read initialization independently of loaded value demand.
-/
namespace SClean.PrivateLoadSafety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem allowed (a : EntryInput) (source target : FragmentV1Machine.State) (slot : Fin 3238)
    (sourceBase : source.machine.x 6 = a.frames) (targetBase : target.machine.x 6 = a.frames)
    (targetRegions : target.entry.regions = entryRegions lexerS3 a) (frameNoWrap : a.frames.toNat+25904 ≤ 2^64)
    (initialized : ∀ offset, offset < 25904 → source.initialized (a.frames+BitVec.ofNat 64 offset) = target.initialized (a.frames+BitVec.ofNat 64 offset))
    (sourceAllowed : FragmentV1Machine.AccessAllowed source ⟨true,source.machine.x 6+BitVec.ofNat 64 (8*slot.val),8⟩) :
    FragmentV1Machine.AccessAllowed target ⟨true,target.machine.x 6+BitVec.ofNat 64 (8*slot.val),8⟩ := by
  obtain ⟨nowrap,region,member,regionNoWrap,lower,upper,permission⟩ := sourceAllowed
  change (source.machine.x 6+BitVec.ofNat 64 (8*slot.val)).toNat+8 ≤ 2^64 at nowrap
  change ∀ i, i < 8 → source.initialized (source.machine.x 6+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 i) = true at permission
  have offsetBound : 8*slot.val+8 ≤ 25904 := by have := slot.isLt; omega
  have address : (a.frames+BitVec.ofNat 64 (8*slot.val)).toNat = a.frames.toNat+8*slot.val :=
    Lower.add_toNat _ _ (by omega)
  refine ⟨?_,privateFrameRegion lexerS3 a,?_,?_,?_,?_,?_⟩
  · change (target.machine.x 6+BitVec.ofNat 64 (8*slot.val)).toNat+8 ≤ 2^64
    rw [targetBase,←sourceBase]
    exact nowrap
  · rw [targetRegions]
    exact privateFrameRegion_mem lexerS3 a
  · exact frameNoWrap
  · change a.frames.toNat ≤ (target.machine.x 6+BitVec.ofNat 64 (8*slot.val)).toNat
    rw [targetBase,address]
    omega
  · change (target.machine.x 6+BitVec.ofNat 64 (8*slot.val)).toNat+8 ≤ a.frames.toNat+25904
    rw [targetBase,address]
    omega
  · change ∀ i, i < 8 → target.initialized (target.machine.x 6+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 i) = true
    intro i bound
    have before := permission i bound
    rw [sourceBase] at before
    have equal := initialized (8*slot.val+i) (by omega)
    rw [BitVec.ofNat_add,←BitVec.add_assoc] at equal
    rw [targetBase,←equal]
    exact before

#print axioms allowed
end SClean.PrivateLoadSafety
