import Validator.Lower.FragmentV1.Calls

/-!
[inferred] The argument-capture prefix consists only of stores: no source
argument or allocated host register is touched before capture completes.
This is a prefix theorem, not the missing artifact-to-StateRel theorem.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — ingress starts with actual raw argument registers and uninitialized homes.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
open FragmentV1Machine
namespace Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

abbrev RegisterSlot := Fin 31 × Nat

def saveSlots (slots : List RegisterSlot) : List Arm64.Instr :=
  slots.map fun (r, offset) => .memory false .x (reg r) (reg 6) (.offset (BitVec.ofNat 64 offset))

theorem saveSlots_cons (slot : RegisterSlot) (tail : List RegisterSlot) :
    saveSlots (slot :: tail) =
      .memory false .x (reg slot.1) (reg 6) (.offset (BitVec.ofNat 64 slot.2)) :: saveSlots tail := rfl

theorem saveSlots_x (slots : List RegisterSlot) (s : Arm64.State) (r : Fin 31) :
    (Lower.execList (saveSlots slots) s).x r = s.x r := by
  induction slots generalizing s with
  | nil => rfl
  | cons slot slots ih =>
    rcases slot with ⟨src, offset⟩
    rw [saveSlots_cons, Lower.execList_cons, ih]
    simp [store_offset]

theorem saveSlots_read_frame (slots : List RegisterSlot) (s : Arm64.State) (base addr : Addr)
    (bytes : Nat) (hb : s.x 6 = base)
    (hd : ∀ slot ∈ slots, ∀ i, i < bytes → ∀ j, j < 8 →
      addr+BitVec.ofNat 64 i ≠ base+BitVec.ofNat 64 slot.2+BitVec.ofNat 64 j) :
    (Lower.execList (saveSlots slots) s).mem.readLE addr bytes = s.mem.readLE addr bytes := by
  induction slots generalizing s with
  | nil => rfl
  | cons slot slots ih =>
    rcases slot with ⟨src, offset⟩
    rw [saveSlots_cons, Lower.execList_cons]
    rw [ih _ (by simp [store_offset, hb]) (fun slot hslot => hd slot (by simp [hslot]))]
    rw [store_offset _ .x _ _ _ (by decide)]
    apply readLE_writeLE_frame
    exact fun i hi j hj => by simpa [hb] using hd (src, offset) (by simp) i hi j hj

def SlotsDisjoint (base : Addr) (slots : List RegisterSlot) : Prop :=
  slots.Pairwise fun x y => ∀ i, i < 8 → ∀ j, j < 8 →
    base+BitVec.ofNat 64 x.2+BitVec.ofNat 64 i ≠
      base+BitVec.ofNat 64 y.2+BitVec.ofNat 64 j

theorem saveSlots_value (slots : List RegisterSlot) (s : Arm64.State) (base : Addr)
    (hb : s.x 6 = base) (hd : SlotsDisjoint base slots)
    (slot : RegisterSlot) (hslot : slot ∈ slots) :
    (Lower.execList (saveSlots slots) s).mem.readLE (base+BitVec.ofNat 64 slot.2) 8 = s.x slot.1 := by
  induction slots generalizing s with
  | nil => simp at hslot
  | cons head tail ih =>
    rcases head with ⟨src, offset⟩
    have hp := List.pairwise_cons.mp hd
    rcases List.mem_cons.mp hslot with he | hm
    · subst slot
      rw [saveSlots_cons, Lower.execList_cons]
      rw [saveSlots_read_frame tail _ base _ 8 (by simp [store_offset, hb])
        (fun slot hslot i hi j hj => hp.1 slot hslot i hi j hj)]
      rw [store_offset _ .x _ _ _ (by decide)]
      simp only [hb]
      exact readLE_writeLE _ _ 8 (s.x src) (by decide)
    · rw [saveSlots_cons, Lower.execList_cons]
      rw [ih _ (by simp [store_offset, hb]) hp.2 hm]
      simp [store_offset]

/-- Initialization does not need caller-provided private-home bits or disjoint
slots. Distinctness is needed separately to retain the captured values. -/
theorem saveSlots_initialized (slots : List RegisterSlot) (s : FragmentV1Machine.State)
    (slot : RegisterSlot) (hslot : slot ∈ slots) :
    SlotInitialized (Word.execute (saveSlots slots) s)
      (s.machine.x 6+BitVec.ofNat 64 slot.2) := by
  induction slots generalizing s with
  | nil => simp at hslot
  | cons head tail ih =>
    rcases head with ⟨src, offset⟩
    rcases List.mem_cons.mp hslot with he | hm
    · subst slot
      intro j hj
      apply Word.execute_initialized (saveSlots tail) (Word.exec _ s)
      exact store_initializes s .x (reg src) 6 (BitVec.ofNat 64 offset) j hj
    · have hh := ih (Word.exec (.memory false .x (reg src) (reg 6) (.offset (BitVec.ofNat 64 offset))) s) hm
      rw [saveSlots_cons]
      simpa [Word.exec, store_offset, Word.execute] using hh

def captureSlots (offsets : Fin 7 → Nat) : List RegisterSlot :=
  (List.finRange 7).map fun j => (⟨j.val, by omega⟩, offsets j)

def captureArguments (offsets : Fin 7 → Nat) : List Arm64.Instr :=
  saveSlots (captureSlots offsets)

theorem capture_preserves_arguments (offsets : Fin 7 → Nat) (s : FragmentV1Machine.State)
    (r : Fin 31) : (Word.execute (captureArguments offsets) s).machine.x r = s.machine.x r := by
  rw [Word.execute_machine]
  exact saveSlots_x _ s.machine r

theorem capture_initialized (offsets : Fin 7 → Nat) (s : FragmentV1Machine.State) (j : Fin 7) :
    SlotInitialized (Word.execute (captureArguments offsets) s)
      (s.machine.x 6+BitVec.ofNat 64 (offsets j)) := by
  apply saveSlots_initialized _ s (⟨j.val, by omega⟩, offsets j)
  exact List.mem_map.mpr ⟨j, List.mem_finRange j, rfl⟩

theorem capture_value (offsets : Fin 7 → Nat) (s : FragmentV1Machine.State) (j : Fin 7)
    (hd : SlotsDisjoint (s.machine.x 6) (captureSlots offsets)) :
    (Word.execute (captureArguments offsets) s).machine.mem.readLE
      (s.machine.x 6+BitVec.ofNat 64 (offsets j)) 8 = s.machine.x ⟨j.val, by omega⟩ := by
  rw [Word.execute_machine]
  apply saveSlots_value _ s.machine _ rfl hd (⟨j.val, by omega⟩, offsets j)
  exact List.mem_map.mpr ⟨j, List.mem_finRange j, rfl⟩

/-- Encoded ingress-prefix theorem from raw state; no initialized slots assumed. -/
theorem encoded_capture (p : Program) (a : EntryInput) (raw : Arm64.State)
    (offsets : Fin 7 → Nat)
    (hd : Word.Decodes (captureArguments offsets) (lift p a raw))
    (hslots : SlotsDisjoint (raw.x 6) (captureSlots offsets)) :
    ∃ t, FragmentV1Machine.run 7 (lift p a raw) = some t ∧
      t.entry = (lift p a raw).entry ∧
      (∀ j : Fin 7, t.machine.mem.readLE (raw.x 6+BitVec.ofNat 64 (offsets j)) 8 =
        raw.x ⟨j.val, by omega⟩) ∧
      (∀ j : Fin 7, SlotInitialized t (raw.x 6+BitVec.ofNat 64 (offsets j))) ∧
      (∀ r : Fin 31, t.machine.x r = raw.x r) := by
  refine ⟨Word.execute (captureArguments offsets) (lift p a raw), ?_,
    Word.execute_entry _ _, fun j => capture_value offsets _ j hslots,
    fun j => capture_initialized offsets _ j, fun r => capture_preserves_arguments offsets _ r⟩
  have hlen : (captureArguments offsets).length = 7 := by
    simp [captureArguments, saveSlots, captureSlots]
  simpa [hlen] using Word.run_of_decodes _ (lift p a raw) hd

#print axioms saveSlots_value
#print axioms capture_initialized
#print axioms encoded_capture
end Recipe
end Validator.Lower.FragmentV1
