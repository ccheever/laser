import SPromote.ContextMemory
import SPromote.PrivateSlots
import SPromote.ShapeSound

/-!
[inferred] Address-taken cells are aligned, bounded, retained, and disjoint
from saved links. Their existing finite certificate supplies all four facts.
-- @ref LLP 0002.003#118-s4-the-route — reuse checked borrowed-cell placement and initialization.
-/
namespace SPromote.BorrowedFacts
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem checked (offset : Nat) (member : offset ∈ Context.proposal.taken) :
    offset%8 = 0 ∧ offset+8 ≤ 25904 ∧ Static.plan (100000+offset) = 100000+offset ∧ offset ∉ Context.links := by
  have checked := ContextFacts.frames_checked
  simp only [Context.frameCheck,Bool.and_eq_true] at checked
  have fact := List.all_eq_true.mp checked.1.2 offset member
  simp only [Bool.and_eq_true,decide_eq_true_eq] at fact
  refine ⟨fact.1.1.1,fact.1.1.2,fact.1.2,?_⟩
  exact ShapeSound.not_contains Context.links offset fact.2

theorem slot (offset : Nat) (member : offset ∈ Context.proposal.taken) :
    ∃ slot : Fin 3238, offset = 8*slot.val ∧
      Static.plan (ScalarMachine.slotName slot) = ScalarMachine.slotName slot ∧ 8*slot.val ∉ Context.links := by
  have facts := checked offset member
  let slot : Fin 3238 := ⟨offset/8,by omega⟩
  have value : offset = 8*slot.val := by dsimp [slot]; omega
  exact ⟨slot,value,by simpa only [ScalarMachine.slotName,←value] using facts.2.2.1,by simpa only [←value] using facts.2.2.2⟩

theorem initialized (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (related : Boundary.Related frame code host context index source target)
    (offset : Nat) (member : offset ∈ Context.proposal.taken) :
    ∀ byte, byte < 8 → source.initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) = true →
      target.initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) = true := by
  obtain ⟨slot,value,fixed,_⟩ := slot offset member
  rw [value]
  exact related.retainedInit slot fixed

#print axioms initialized
end SPromote.BorrowedFacts
