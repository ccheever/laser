import SPromote.BorrowedFacts

/-!
[inferred] Public and borrowed-word accesses cannot overwrite saved link
origins. This is independent of equality of ordinary scalar payloads.
-- @ref LLP 0002.003#118-s4-the-route — frame relocated return-address cells through indirect memory.
-/
namespace SPromote.ProtectedMemory
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem link_bounds (offset : Nat) (member : offset ∈ Context.links) : offset%8 = 0 ∧ offset+8 ≤ 25904 := by
  have checked := ContextFacts.frames_checked
  simp only [Context.frameCheck,Bool.and_eq_true] at checked
  have fact := List.all_eq_true.mp checked.2 offset member
  simp only [Bool.and_eq_true,decide_eq_true_eq] at fact
  exact fact.1

theorem borrowed (frame : Addr) (nowrap : frame.toNat+25904 ≤ 2^64) (offset : Nat) (member : offset ∈ Context.proposal.taken) :
    Scope.Outside frame Context.links (frame+BitVec.ofNat 64 offset) 8 := by
  obtain ⟨slot,value,_,notLink⟩ := BorrowedFacts.slot offset member
  rw [value]
  exact Scope.direct_slot frame 3238 Context.links nowrap
    (fun offset member => (link_bounds offset member).1) (fun offset member => (link_bounds offset member).2) slot notLink

theorem classified (frame code : Addr) (event : Lower.Access) (nowrap : frame.toNat+25904 ≤ 2^64)
    (classified : AccessClass.Classified frame code Context.proposal.taken event) :
    Scope.Outside frame Context.links event.addr event.bytes := by
  apply AccessScope.protected_outside frame 3238 Context.proposal.taken Context.links event.addr event.bytes _
    (fun offset member => (link_bounds offset member).2) (borrowed frame nowrap)
  rcases classified with data | privateWord
  · exact Or.inl (AccessClass.data_outside frame code event.addr event.bytes nowrap data)
  · exact Or.inr privateWord

#print axioms classified
end SPromote.ProtectedMemory
