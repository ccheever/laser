import SPromote.MemoryFrame

/-!
[inferred] Undefined private bytes impose no equality requirement. Retained
bytes use initialization implication; target-only spills can only strengthen
it, while an omitted source store must be outside the retained-byte domain.
-- @ref LLP 0002.003#118-s4-the-route — preserve initialized reads without materializing undefined homes.
-/
namespace SPromote.Initialization
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def LeOn (domain : Addr → Prop) (source target : FragmentV1Machine.State) : Prop :=
  ∀ address, domain address → source.initialized address = true → target.initialized address = true

def Retained (frame : Addr) (address : Addr) : Prop :=
  ∃ slot : Fin 3238, Static.plan (ScalarMachine.slotName slot) = ScalarMachine.slotName slot ∧
    ∃ byte, byte < 8 ∧ address = frame+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte

theorem retained_of_slots (frame : Addr) (source target : FragmentV1Machine.State)
    (slots : ∀ slot : Fin 3238, Static.plan (ScalarMachine.slotName slot) = ScalarMachine.slotName slot →
      ∀ byte, byte < 8 → source.initialized (frame+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true →
        target.initialized (frame+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true) :
    LeOn (Retained frame) source target := by
  rintro address ⟨slot,fixed,byte,bound,rfl⟩ initialized
  exact slots slot fixed byte bound initialized

theorem common_writes (domain : Addr → Prop) (source target : FragmentV1Machine.State)
    (left right : Arm64.Instr)
    (same : Arm64.Conformance.stores left source.machine = Arm64.Conformance.stores right target.machine)
    (related : LeOn domain source target) :
    LeOn domain (Word.exec left source) (Word.exec right target) := by
  intro address member initialized
  have written := MemoryFrame.written_equal source.machine target.machine left right same address
  simp only [Word.exec,Bool.or_eq_true] at initialized ⊢
  rcases initialized with before | stored
  · exact Or.inl (related address member before)
  · exact Or.inr (written ▸ stored)

theorem target_write (domain : Addr → Prop) (source target : FragmentV1Machine.State)
    (instruction : Arm64.Instr) (related : LeOn domain source target) :
    LeOn domain source (Word.exec instruction target) := by
  intro address member initialized
  simp only [Word.exec,Bool.or_eq_true]
  exact Or.inl (related address member initialized)

theorem source_frame (domain : Addr → Prop) (source target : FragmentV1Machine.State)
    (instruction : Arm64.Instr)
    (outside : ∀ address, domain address → ∀ base bytes,
      (base,bytes) ∈ Arm64.Conformance.stores instruction source.machine →
      ∀ byte, byte < bytes → address ≠ base+BitVec.ofNat 64 byte)
    (related : LeOn domain source target) : LeOn domain (Word.exec instruction source) target := by
  intro address member initialized
  apply related address member
  rw [exec_initialized_outside instruction source address (outside address member)] at initialized
  exact initialized

theorem omitted_slot (frame : Addr) (source target : FragmentV1Machine.State)
    (input : Fin 31) (slot : Fin 3238)
    (frameBase : source.machine.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (promoted : Static.plan (ScalarMachine.slotName slot) ≠ ScalarMachine.slotName slot)
    (related : LeOn (Retained frame) source target) :
    LeOn (Retained frame)
      (Word.exec (.memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source) target := by
  apply source_frame _ source target _ _ related
  rintro address ⟨other,fixed,byte,byteBound,rfl⟩ base bytes stores written writtenBound
  simp only [Arm64.Conformance.stores,Arm64.address,List.mem_singleton,Arm64.Size.bytes,Prod.mk.injEq] at stores
  rcases stores with ⟨rfl,rfl⟩
  change frame+BitVec.ofNat 64 (8*other.val)+BitVec.ofNat 64 byte ≠
    source.machine.x 6+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 written
  rw [frameBase]
  have different : other ≠ slot := by intro same; subst other; exact promoted fixed
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
    PrivateMemory.slot_bytes_disjoint frame 3238 nowrap other slot different byte written byteBound writtenBound

#print axioms common_writes
#print axioms omitted_slot
end SPromote.Initialization
