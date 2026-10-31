import SDscan.SourceWitness
import SPromote.ProtectedMemory

/-! [inferred] Forget code placement while retaining private-frame provenance.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — distinguish public accesses and explicitly borrowed frame words.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def FrameClass (frame : Addr) (address : Addr) (width : Nat) : Prop :=
  (∀ byte, byte < width → ¬(frame.toNat ≤ (address+BitVec.ofNat 64 byte).toNat ∧
    (address+BitVec.ofNat 64 byte).toNat < frame.toNat+25904)) ∨
  (width = 8 ∧ ∃ offset ∈ SPromote.Context.proposal.taken, address = frame+BitVec.ofNat 64 offset)

theorem forget_class (frame code : Addr) (event : Lower.Access)
    (classified : SPromote.AccessClass.Classified frame code SPromote.Context.proposal.taken event) :
    FrameClass frame event.addr event.bytes := by
  rcases classified with data | borrowed
  · exact Or.inl (fun byte bound => (data byte bound).1)
  · exact Or.inr borrowed

theorem frame_class_outside (frame : Addr) (nowrap : frame.toNat+25904 ≤ 2^64)
    (slot : Fin 3238) (notTaken : 8*slot.val ∉ SPromote.Context.proposal.taken)
    (address : Addr) (width : Nat) (classified : FrameClass frame address width) :
    SPromote.Scope.Outside frame [8*slot.val] address width := by
  rcases classified with externalBytes | ⟨rfl,offset,member,rfl⟩
  · intro byte bound off protectedMember k small equal
    have same : off = 8*slot.val := List.mem_singleton.mp protectedMember
    subst off
    have slotBound := slot.isLt
    have value := Lower.add_toNat frame (8*slot.val+k) (by omega)
    have inside : frame.toNat ≤ (frame+BitVec.ofNat 64 (8*slot.val+k)).toNat ∧
        (frame+BitVec.ofNat 64 (8*slot.val+k)).toNat < frame.toNat+25904 := by
      rw [value]
      omega
    have outside := externalBytes byte bound
    apply outside
    rw [←equal] at inside
    exact inside
  · obtain ⟨borrowed,encoding,_value,_notLink⟩ := SPromote.BorrowedFacts.slot offset member
    rw [encoding]
    apply SPromote.Scope.direct_slot frame 3238 [8*slot.val] nowrap
      (fun off protectedMember => by have same := List.mem_singleton.mp protectedMember; rw [same]; omega)
      (fun off protectedMember => by have same := List.mem_singleton.mp protectedMember; rw [same]; have := slot.isLt; omega)
      borrowed
    intro present
    have same : 8*borrowed.val = 8*slot.val := List.mem_singleton.mp present
    apply notTaken
    rw [←same,←encoding]
    exact member

end SDscan.Split.InlineIdent
