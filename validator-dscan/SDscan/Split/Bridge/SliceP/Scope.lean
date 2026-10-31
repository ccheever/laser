import SDscan.Split.Bridge.Statements
import SPromote.BorrowedFacts

/-! [inferred] Good slots exclude every borrowed cell, so the existing shape
store classification protects any such set, independently of either consumer.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain actual store-byte scope for arbitrary protected homes.
-/
namespace SDscan.Split.Bridge.SliceP
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

theorem borrowed_scope (frame : Addr) (slots : List Nat) (good : GoodSlots slots)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (offset : Nat) (member : offset ∈ SPromote.Context.proposal.taken) :
    SPromote.Scope.Outside frame slots (frame+BitVec.ofNat 64 offset) 8 := by
  obtain ⟨slot,equal,_fixed,_link⟩ := SPromote.BorrowedFacts.slot offset member
  have separate : offset ∉ slots := by
    intro present
    exact (good offset present).2.2 member
  rw [equal] at separate ⊢
  exact SPromote.Scope.direct_slot frame 3238 slots nowrap
    (fun offset present => (good offset present).1)
    (fun offset present => (good offset present).2.1) slot separate

theorem classified_scope (frame : Addr) (slots : List Nat) (good : GoodSlots slots)
    (nowrap : frame.toNat+25904 ≤ 2^64) (event : Lower.Access)
    (classified : HelperIdent.FrameScope.Classified frame event) :
    SPromote.Scope.Outside frame slots event.addr event.bytes := by
  rcases classified with external | ⟨width,offset,member,address⟩
  · intro byte bound offset present other small equal
    apply external byte bound
    have limit := (good offset present).2.1
    rw [equal,SPromote.PrivateMemory.byte_toNat frame (offset+other) 25904 nowrap (by omega)]
    omega
  · rw [width,address]
    exact borrowed_scope frame slots good nowrap offset member

#print axioms classified_scope
end SDscan.Split.Bridge.SliceP
