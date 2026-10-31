import SDscan.Split.HelperIdent.StoreFacts

/-! [inferred] Indirect stores preserve every ignored private cell because
the source access monitor excludes those exact bytes, including ghosts.
-- @ref LLP 0002.003#34-producers — preserve private live homes under actual indirect accesses.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem outside_store_cell (a : EntryInput) (s : FragmentV1Machine.State) (size : Size) (rt rn : Reg) (mode : Address)
    (offset : Nat) (member : offset ∈ ignoredSlots)
    (outside : ∀ j, j < size.bytes → SPromote.PrivateMemory.Outside a.frames ignoredSlots ((Arm64.address s.machine rn mode).1+BitVec.ofNat 64 j)) :
    ∀ byte, byte < 8 →
      (Word.exec (.memory false size rt rn mode) s).machine.mem (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
        s.machine.mem (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) ∧
      (Word.exec (.memory false size rt rn mode) s).initialized (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
        s.initialized (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) := by
  intro byte bound
  apply SPromote.MemoryFrame.exec_frame (fun address => address = a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) _ s ?_ _ rfl
  intro address equal target bytes stores j jb
  subst address
  have event := List.mem_singleton.mp stores
  cases event
  apply Ne.symm
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using outside j jb offset member byte bound

#print axioms outside_store_cell
end SDscan.Split.HelperIdent.Contextual
