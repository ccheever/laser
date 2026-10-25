import Validator.Lower.FragmentV1.Egress
import Validator.Lower.FragmentV1.Paths

/-!
[inferred] Derive spill/capture and reload safety from the private frame's
entry footprint. Full-slot stores require no initialized destination byte;
reloads require precisely the eight bytes established by the earlier spill.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — private accesses are checked against the actual entry regions.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

def frameRegion (p : Program) (a : EntryInput) : Showcase.FragmentV1.Region :=
  ⟨p.entry.frameArea,.frames,a.frames,p.entry.frameBytes,p.entry.frameAlignment,true⟩

theorem slot_access (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
    (off : Nat) (load : Bool) (hb : s.machine.x 6 = a.frames)
    (hm : frameRegion p a ∈ s.entry.regions) (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (ho : off+8 ≤ p.entry.frameBytes)
    (hi : load = true → SlotInitialized s (a.frames+BitVec.ofNat 64 off)) :
    AccessAllowed s ⟨load,a.frames+BitVec.ofNat 64 off,8⟩ := by
  have hv := Lower.add_toNat a.frames off (by omega)
  refine ⟨?_, frameRegion p a, hm, hn, ?_, ?_, ?_⟩
  · change (a.frames+BitVec.ofNat 64 off).toNat+8 ≤ 2^64
    rw [hv]; omega
  · change a.frames.toNat ≤ (a.frames+BitVec.ofNat 64 off).toNat
    rw [hv]; omega
  · change (a.frames+BitVec.ofNat 64 off).toNat+8 ≤ a.frames.toNat+p.entry.frameBytes
    rw [hv]; omega
  · cases load
    · exact ⟨rfl, (by change BufferRole.frames ≠ .source; decide),
        (by change BufferRole.frames ≠ .constant; decide)⟩
    · exact hi rfl

theorem slot_instruction_safe (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
    (r : Fin 31) (off : Nat) (load : Bool) (hb : s.machine.x 6 = a.frames)
    (hm : frameRegion p a ∈ s.entry.regions) (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (ho : off+8 ≤ p.entry.frameBytes)
    (hi : load = true → SlotInitialized s (a.frames+BitVec.ofNat 64 off)) :
    ∀ access ∈ Lower.accesses (.memory load .x (reg r) (reg 6) (.offset (BitVec.ofNat 64 off))) s.machine,
      AccessAllowed s access := by
  intro access ha
  have he : access = ⟨load,a.frames+BitVec.ofNat 64 off,8⟩ := by
    simpa [Lower.accesses, Arm64.address, hb, Arm64.Size.bytes] using ha
  subst access
  exact slot_access p a s off load hb hm hn ho hi

theorem saveSlots_safe (p : Program) (a : EntryInput) (slots : List RegisterSlot)
    (s : FragmentV1Machine.State) (hb : s.machine.x 6 = a.frames)
    (hm : frameRegion p a ∈ s.entry.regions) (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (ho : ∀ slot ∈ slots, slot.2+8 ≤ p.entry.frameBytes) :
    Word.Safe (saveSlots slots) s := by
  induction slots generalizing s with
  | nil => trivial
  | cons head tail ih =>
    rw [saveSlots_cons]
    refine ⟨slot_instruction_safe p a s head.1 head.2 false hb hm hn
      (ho head (by simp)) (by simp), ?_⟩
    apply ih (Word.exec _ s) ?_ hm (fun slot hslot => ho slot (by simp [hslot]))
    change (Arm64.exec (.memory false .x (reg head.1) (reg 6) (.offset (BitVec.ofNat 64 head.2))) s.machine).x 6 = _
    simpa [store_offset] using hb

theorem restoreSlots_initialized (slots : List RegisterSlot) (s : FragmentV1Machine.State) :
    (Word.execute (restoreSlots slots) s).initialized = s.initialized := by
  induction slots generalizing s with
  | nil => rfl
  | cons head tail ih =>
    rw [restoreSlots_cons, Word.execute, ih]
    exact load_initialization _ _ _ _ _

theorem restoreSlots_safe (p : Program) (a : EntryInput) (slots : List RegisterSlot)
    (s : FragmentV1Machine.State) (hb : s.machine.x 6 = a.frames)
    (hm : frameRegion p a ∈ s.entry.regions) (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (hr : ∀ slot ∈ slots, slot.1 ≠ 6)
    (ho : ∀ slot ∈ slots, slot.2+8 ≤ p.entry.frameBytes)
    (hi : ∀ slot ∈ slots, SlotInitialized s (a.frames+BitVec.ofNat 64 slot.2)) :
    Word.Safe (restoreSlots slots) s := by
  induction slots generalizing s with
  | nil => trivial
  | cons head tail ih =>
    rw [restoreSlots_cons]
    refine ⟨slot_instruction_safe p a s head.1 head.2 true hb hm hn
      (ho head (by simp)) (fun _ => hi head (by simp)), ?_⟩
    apply ih (Word.exec _ s) ?_ hm
      (fun slot hs => hr slot (by simp [hs])) (fun slot hs => ho slot (by simp [hs])) ?_
    · change (Arm64.exec (.memory true .x (reg head.1) (reg 6) (.offset (BitVec.ofNat 64 head.2))) s.machine).x 6 = _
      simpa [load_offset, write_reg_other, Ne.symm (hr head (by simp))] using hb
    · intro slot hs
      have he := load_initialization s .x (reg head.1) (reg 6) (.offset (BitVec.ofNat 64 head.2))
      simpa only [SlotInitialized, he] using hi slot (by simp [hs])

def spillSlots (layout : FunctionFrame) : List RegisterSlot :=
  layout.homes.filterMap fun home => home.register.map fun r => (r,layout.offset+home.offset)

theorem allocation_slot_bound (p : Program) (candidate : AllocationCandidate)
    (h : AllocationValid p candidate) (layout : FunctionFrame) (hl : layout ∈ candidate.frames)
    (off : Nat) (ho : off ∈ layout.slots) : layout.offset+off+8 ≤ p.entry.frameBytes := by
  obtain ⟨_, _, hf, _⟩ := h
  have hx := hf layout hl
  have hb := hx.2.2.2.1
  have hs := hx.2.2.2.2.2.1 off ho
  omega

/-- Checker validity provides every spill's byte bound; no liveness or value
initialization assumption is needed even for undefined source locals. -/
theorem spillSlots_bound (p : Program) (candidate : AllocationCandidate)
    (h : AllocationValid p candidate) (layout : FunctionFrame) (hl : layout ∈ candidate.frames) :
    ∀ slot ∈ spillSlots layout, slot.2+8 ≤ p.entry.frameBytes := by
  intro slot hs
  obtain ⟨home, hh, he⟩ := List.mem_filterMap.mp hs
  cases hr : home.register with
  | none => simp [hr] at he
  | some r =>
    have heq : slot = (r,layout.offset+home.offset) := by simpa [hr] using he.symm
    subst slot
    apply allocation_slot_bound p candidate h layout hl home.offset
    simp [FunctionFrame.slots, List.mem_map.mpr ⟨home,hh,rfl⟩]

theorem spills_safe_of_stateRel (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (layout : FunctionFrame)
    (hr : StateRel p image a ir s) (ha : AllocationValid p image.allocation)
    (hl : layout ∈ image.allocation.frames) :
    Word.Safe (saveSlots (spillSlots layout)) s := by
  apply saveSlots_safe p a _ s hr.frameBase ?_ hr.artifactEntry.frameNoWrap
    (spillSlots_bound p image.allocation ha layout hl)
  rw [hr.snapshot.2]
  simp [frameRegion, privateFrameRegion, entryRegions]

/-- A callee may change arbitrary scratch registers. Only x6 and its caller's
saved slot contents are needed to recover every allocated register. -/
theorem spill_reload_values (slots : List RegisterSlot) (s afterCall : Arm64.State)
    (hslots : SlotsDisjoint (s.x 6) slots) (hregs : slots.Pairwise (fun x y => x.1 ≠ y.1))
    (hbase : ∀ slot ∈ slots, slot.1 ≠ 6) (hb : afterCall.x 6 = s.x 6)
    (hcallee : ∀ slot ∈ slots,
      afterCall.mem.readLE (s.x 6+BitVec.ofNat 64 slot.2) 8 =
        (Lower.execList (saveSlots slots) s).mem.readLE (s.x 6+BitVec.ofNat 64 slot.2) 8) :
    ∀ slot ∈ slots, (Lower.execList (restoreSlots slots) afterCall).x slot.1 = s.x slot.1 := by
  intro slot hm
  exact (restoreSlots_value slots afterCall (s.x 6) hb hbase hregs slot hm).trans
    ((hcallee slot hm).trans (saveSlots_value slots s (s.x 6) rfl hslots slot hm))

#print axioms spills_safe_of_stateRel
#print axioms spill_reload_values
#print axioms saveSlots_safe
#print axioms restoreSlots_safe
#print axioms spillSlots_bound
end Recipe
end Validator.Lower.FragmentV1
