import Validator.Lower.FragmentV1.PhysicalIngress
import Validator.Lower.FragmentV1.RecipeSyntax

/-!
[inferred] The generic boundary permits frames beyond the direct scaled-offset
range. Capture therefore uses the certificate's compact memory recipe rather
than assuming that every private slot fits one instruction.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve raw arguments through address materialization.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

def capture (slots : List RegisterSlot) : List Arm64.Instr :=
  slots.flatMap fun slot => compactMemoryAt false .x slot.1 6 slot.2

theorem capture_cons (slot : RegisterSlot) (slots : List RegisterSlot) :
    capture (slot::slots) = compactMemoryAt false .x slot.1 6 slot.2 ++ capture slots := rfl

theorem capture_other (slots : List RegisterSlot) (s : Arm64.State) (r : Fin 31)
    (hr : r ≠ 17) : (Lower.execList (capture slots) s).x r = s.x r := by
  induction slots generalizing s with
  | nil => rfl
  | cons slot slots ih =>
    rw [capture_cons, Lower.execList_append, ih]
    exact compactMemoryAt_store_other _ _ _ _ _ _ (by decide) hr

theorem capture_read_frame (slots : List RegisterSlot) (s : Arm64.State)
    (base addr : Addr) (bytes : Nat) (hb : s.x 6 = base)
    (hsrc : ∀ slot ∈ slots, slot.1 ≠ 17)
    (hd : ∀ slot ∈ slots, ∀ i, i < bytes → ∀ j, j < 8 →
      addr+BitVec.ofNat 64 i ≠ base+BitVec.ofNat 64 slot.2+BitVec.ofNat 64 j) :
    (Lower.execList (capture slots) s).mem.readLE addr bytes = s.mem.readLE addr bytes := by
  induction slots generalizing s with
  | nil => rfl
  | cons slot slots ih =>
    rw [capture_cons, Lower.execList_append]
    rw [ih _ ((compactMemoryAt_store_other _ _ _ _ _ _ (by decide) (by decide)).trans hb)
      (fun slot hm => hsrc slot (by simp [hm])) (fun slot hm => hd slot (by simp [hm]))]
    rw [compactMemoryAt_store _ _ _ _ _ (by decide) (by decide) (hsrc slot (by simp)), hb]
    exact readLE_writeLE_frame _ _ _ _ _ _ (hd slot (by simp))

theorem capture_value (slots : List RegisterSlot) (s : Arm64.State) (base : Addr)
    (hb : s.x 6 = base) (hd : SlotsDisjoint base slots)
    (hsrc : ∀ slot ∈ slots, slot.1 ≠ 17) (slot : RegisterSlot) (hm : slot ∈ slots) :
    (Lower.execList (capture slots) s).mem.readLE (base+BitVec.ofNat 64 slot.2) 8 = s.x slot.1 := by
  induction slots generalizing s with
  | nil => simp at hm
  | cons head slots ih =>
    obtain ⟨hfirst, hrest⟩ := List.pairwise_cons.mp hd
    rcases List.mem_cons.mp hm with rfl | hm
    · rw [capture_cons, Lower.execList_append]
      rw [capture_read_frame slots _ base _ 8
        ((compactMemoryAt_store_other _ _ _ _ _ _ (by decide) (by decide)).trans hb)
        (fun slot hm => hsrc slot (by simp [hm])) hfirst]
      rw [compactMemoryAt_store _ _ _ _ _ (by decide) (by decide) (hsrc slot (by simp)), hb]
      exact readLE_writeLE _ _ 8 _ (by decide)
    · rw [capture_cons, Lower.execList_append]
      rw [ih _ ((compactMemoryAt_store_other _ _ _ _ _ _ (by decide) (by decide)).trans hb)
        hrest (fun slot hm => hsrc slot (by simp [hm])) hm]
      exact compactMemoryAt_store_other _ _ _ _ _ _ (by decide) (hsrc slot (by simp [hm]))

theorem capture_initialized (slots : List RegisterSlot) (s : FragmentV1Machine.State)
    (slot : RegisterSlot) (hm : slot ∈ slots) :
    SlotInitialized (Word.execute (capture slots) s) (s.machine.x 6+BitVec.ofNat 64 slot.2) := by
  induction slots generalizing s with
  | nil => simp at hm
  | cons head slots ih =>
    rw [capture_cons, Word.execute_append]
    rcases List.mem_cons.mp hm with rfl | hm
    · intro j hj
      exact Word.execute_initialized _ _ _
        (compactMemoryAt_initializes s slot.1 6 slot.2 (by decide) j hj)
    · have hi := ih (Word.execute (compactMemoryAt false .x head.1 6 head.2) s) hm
      have hb : (Word.execute (compactMemoryAt false .x head.1 6 head.2) s).machine.x 6 = s.machine.x 6 := by
        rw [Word.execute_machine]
        exact compactMemoryAt_store_other _ _ _ _ _ _ (by decide) (by decide)
      simpa only [hb] using hi

theorem capture_linear (slots : List RegisterSlot) : linear (capture slots) = true := by
  induction slots with
  | nil => rfl
  | cons slot slots ih =>
    simp only [capture_cons, linear_append, compactMemoryAt_linear, ih, Bool.and_self]

theorem capture_safe (slots : List RegisterSlot) (p : Program) (a : EntryInput)
    (s : FragmentV1Machine.State) (hb : s.machine.x 6 = a.frames)
    (hm : frameRegion p a ∈ s.entry.regions)
    (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (bounds : ∀ slot ∈ slots, slot.2+8 ≤ p.entry.frameBytes) :
    Word.Safe (capture slots) s := by
  induction slots generalizing s with
  | nil => trivial
  | cons slot slots ih =>
    rw [capture_cons]
    apply (Word.safe_append _ _ s).mpr
    constructor
    · exact compactSlot_safe p a s slot.1 slot.2 false hb hm hn (bounds slot (by simp)) (by simp)
    · apply ih
      · rw [Word.execute_machine]
        exact (compactMemoryAt_store_other _ _ _ _ _ _ (by decide) (by decide)).trans hb
      · simpa only [Word.execute_entry] using hm
      · exact fun slot hs => bounds slot (by simp [hs])

theorem capture_recipe (slots : List RegisterSlot) :
    ActionCode (do for slot in slots do
      Certificate.memoryAt false .x (reg slot.1) 6 slot.2) (capture slots) := by
  induction slots with
  | nil => exact action_pure
  | cons slot slots ih =>
    simpa only [List.forIn_cons, bind_assoc, pure_bind, capture_cons,
      show reg 6 = (6 : Arm64.Reg) by rfl] using
      action_sequence _ _ _ _ (action_memoryAt false .x slot.1 6 slot.2) ih

theorem rawSaveSlots_no_scratch (arguments : Fin 7 → Nat) (link : Nat) :
    ∀ slot ∈ rawSaveSlots arguments link, slot.1 ≠ 17 := by
  intro slot hs
  simp only [rawSaveSlots, List.mem_append, List.mem_singleton] at hs
  rcases hs with (hs | rfl) | hs
  · obtain ⟨j, _, rfl⟩ := List.mem_map.mp hs
    have := j.isLt
    intro he
    have := congrArg Fin.val he
    change j.val = 17 at this
    omega
  · change (30 : Fin 31) ≠ 17
    decide
  · obtain ⟨j, _, rfl⟩ := List.mem_map.mp hs
    intro he
    have := congrArg Fin.val he
    change 19+j.val = 17 at this
    omega

theorem raw_capture_prefix (p : Program) (image : Image) (a : EntryInput) (raw : Arm64.State)
    (arguments : Fin 7 → Nat) (link : Nat) (rest : List Arm64.Instr)
    (hc : InputContract p a raw.mem)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hp : ImagePlacement p image) (hentry : image.entryOffset = 0)
    (hcode : image.intentions = capture (rawSaveSlots arguments link) ++ rest)
    (bounds : ∀ slot ∈ rawSaveSlots arguments link, slot.2+8 ≤ p.entry.frameBytes)
    (disjoint : SlotsDisjoint (raw.x 6) (rawSaveSlots arguments link)) :
    let code := capture (rawSaveSlots arguments link)
    let final := Word.execute code (lift p a raw)
    Word.Prefix image a code.length (lift p a raw) final ∧
    (∀ slot ∈ rawSaveSlots arguments link,
      final.machine.mem.readLE (raw.x 6+BitVec.ofNat 64 slot.2) 8 = raw.x slot.1 ∧
        SlotInitialized final (raw.x 6+BitVec.ofNat 64 slot.2)) ∧
    (∀ r : Fin 31, r ≠ 17 → final.machine.x r = raw.x r) := by
  have hb : raw.x 6 = a.frames := he.2.2.2.2.2.2.2.2
  have hs := capture_safe (rawSaveSlots arguments link) p a (lift p a raw) hb
    (by simp [frameRegion, privateFrameRegion, lift, entryRegions]) ha.frameNoWrap bounds
  have hl := Word.located_of_linear_prefix image _ rest (lift p a raw)
    (capture_linear _) hcode (by simpa [hentry, lift] using ha.pc)
  refine ⟨Word.prefix_of_path p image a _ _ hp ha.placed rfl rfl hc.2.2.2.2.2.2.2.1 ha.aligned
    (by rw [← ha.extent]; exact ha.noWrap) ha.extent hl hs, ?_, ?_⟩
  · intro slot hm
    constructor
    · rw [Word.execute_machine]
      exact capture_value _ raw _ rfl disjoint (rawSaveSlots_no_scratch arguments link) slot hm
    · exact capture_initialized _ (lift p a raw) slot hm
  · intro r hr
    rw [Word.execute_machine]
    exact capture_other _ raw r hr

#print axioms capture_value
#print axioms capture_initialized
#print axioms capture_safe
#print axioms capture_recipe
#print axioms raw_capture_prefix
end Validator.Lower.FragmentV1.Simulation.Boundary
