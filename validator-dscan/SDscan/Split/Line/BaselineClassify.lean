import SDscan.Split.Line.BaselineDomain
import SDscan.Split.Line.FrameProvenance

/-! [observed] The nine address-taken cells exclude both root homes and
all saved links. [inferred] The original access class therefore protects the
entire set needed by this lane, not merely saved return slots.
-- @ref LLP 0002.003#34-producers — recover descriptor protection from the stronger existing access classification.
-/
namespace SDscan.Split.Line.Baseline
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem borrowed_protected : (SPromote.Context.proposal.taken.all fun offset =>
    decide (offset ∉ protectedSlots)) = true := by decide +kernel

theorem borrowed_scope (frame : Addr) (nowrap : frame.toNat+25904 ≤ 2^64)
    (offset : Nat) (member : offset ∈ SPromote.Context.proposal.taken) :
    SPromote.Scope.Outside frame protectedSlots (frame+BitVec.ofNat 64 offset) 8 := by
  obtain ⟨slot,equal,_fixed,_link⟩ := SPromote.BorrowedFacts.slot offset member
  have separate := of_decide_eq_true (List.all_eq_true.mp borrowed_protected offset member)
  rw [equal] at separate ⊢
  exact SPromote.Scope.direct_slot frame 3238 protectedSlots nowrap
    (fun offset member => (protected_slot_bounds offset member).1)
    (fun offset member => (protected_slot_bounds offset member).2) slot separate

theorem classified_scope (frame code : Addr) (event : Lower.Access)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (classified : SPromote.AccessClass.Classified frame code SPromote.Context.proposal.taken event) :
    SPromote.Scope.Outside frame protectedSlots event.addr event.bytes := by
  apply SPromote.AccessScope.protected_outside frame 3238 SPromote.Context.proposal.taken protectedSlots
    event.addr event.bytes _ (fun offset member => (protected_slot_bounds offset member).2) (borrowed_scope frame nowrap)
  rcases classified with data | borrowed
  · exact Or.inl (SPromote.AccessClass.data_outside frame code event.addr event.bytes nowrap data)
  · exact Or.inr borrowed

#print axioms borrowed_protected
#print axioms classified_scope
end SDscan.Split.Line.Baseline
