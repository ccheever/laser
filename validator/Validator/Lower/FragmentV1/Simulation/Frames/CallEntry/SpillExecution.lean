import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.SpillData
import Validator.Lower.FragmentV1.Simulation.Frames.Spill

/-!
[inferred] Execute spill-all while preserving the caller DataRel. Only
active allocated-register homes may change; every descriptor, link, public
byte and ancestor storage slot retains its previous value and initialization.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — fill suspended caller homes before any argument evaluation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Recipe
set_option backward.isDefEq.respectTransparency false

def nonHomeSlots (layout : FunctionFrame) : List Nat :=
  layout.descriptors.flatMap (fun d => [d.baseOffset, d.lengthOffset]) ++
    layout.results ++ layout.temporaries ++ [layout.savedLink]

theorem nonHome_slot (layout : FunctionFrame) (offset : Nat) (member : offset ∈ nonHomeSlots layout) :
    offset ∈ layout.slots := by
  simpa only [FunctionFrame.slots, nonHomeSlots, List.append_assoc] using
    List.mem_append_right (layout.homes.map (·.offset)) member

theorem nonHome_separate (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (offset : Nat) (slot : offset ∈ nonHomeSlots layout) (home : Home) (hm : home ∈ layout.homes) :
    SlotSeparate a.frames (layout.offset + offset) (layout.offset + home.offset) := by
  have checked := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.1
  have shape : layout.slots = layout.homes.map (·.offset) ++ nonHomeSlots layout := by
    simp only [FunctionFrame.slots, nonHomeSlots, List.append_assoc]
  rw [shape] at checked
  have separate := (List.pairwise_append.mp checked).2.2 home.offset
    (List.mem_map.mpr ⟨home, hm, rfl⟩) offset slot
  apply slot_separate a.frames p.entry.frameBytes _ _ noWrap
    (allocation_slot_bound p image.allocation static.allocation layout member offset (nonHome_slot layout offset slot))
    (allocation_slot_bound p image.allocation static.allocation layout member home.offset (home_is_slot layout home hm))
  rcases separate with left | right
  · exact Or.inr (by omega)
  · exact Or.inl (by omega)

theorem spill_outside (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (homes : List Home) (subset : ∀ home ∈ homes, home ∈ layout.homes)
    (s : FragmentV1Machine.State) (a : EntryInput) (base : s.machine.x 6 = a.frames)
    (addr : Addr) (outside : ∀ home ∈ homes, ∀ r, home.register = some r →
      ∀ j, j < 8 → addr ≠ a.frames + BitVec.ofNat 64 (layout.offset + home.offset) + BitVec.ofNat 64 j) :
    (Word.execute (registerCode layout false homes) s).machine.mem addr = s.machine.mem addr ∧
      (Word.execute (registerCode layout false homes) s).initialized addr = s.initialized addr := by
  induction homes generalizing s with
  | nil => exact ⟨rfl, rfl⟩
  | cons home homes ih =>
    rw [registerCode_cons]
    cases register : home.register with
    | none =>
      simpa only [List.nil_append] using ih
        (fun other hm => subset other (by simp [hm])) s base
        (fun other hm r hr => outside other (by simp [hm]) r hr)
    | some r =>
      rw [Word.execute_append]
      let middle := Word.execute (compactMemoryAt false .x r 6 (layout.offset + home.offset)) s
      have first := compactStore_outside s r 6 (layout.offset + home.offset) (by decide)
        (allocated_not_scratch p candidate image static layout member home (subset home (by simp)) r register)
        addr (fun j hj => by simpa only [base] using outside home (by simp) r register j hj)
      have middleBase : middle.machine.x 6 = a.frames := by
        rw [Word.execute_machine]
        exact (compactMemoryAt_store_other _ _ _ _ _ _ (by decide) (by decide)).trans base
      have last := ih (fun other hm => subset other (by simp [hm])) middle middleBase
        (fun other hm r hr => outside other (by simp [hm]) r hr)
      exact ⟨last.1.trans first.1, last.2.trans first.2⟩

theorem encoded_spill_data (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (function : layout.function = ir.frame.function)
    (located : Word.Located image (registerCode layout false layout.homes) s) :
    ∃ t, t = Word.execute (registerCode layout false layout.homes) s ∧ Word.Segment image s t ∧
      DataRel p image a ir t ∧
      (∀ home ∈ layout.homes, ∀ r, home.register = some r →
        t.machine.mem.readLE (homeAddress a layout home) 8 = s.machine.x r) ∧
      (∀ other ∈ image.allocation.frames, other ≠ layout → ∀ offset ∈ other.slots,
        SlotSame s t (a.frames + BitVec.ofNat 64 (other.offset + offset))) := by
  obtain ⟨pc, related⟩ := data
  obtain ⟨t, same, segment, spilled, registers, others⟩ :=
    encoded_spill p candidate image static a ir s ⟨pc, related⟩ layout member located
  have noWrap := related.artifactEntry.frameNoWrap
  have base : s.machine.x 6 = a.frames := related.frameBase
  have nonHome (offset : Nat) (slot : offset ∈ nonHomeSlots layout) :
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + offset)) := by
    rw [same]
    exact registerCode_store_slotSame p candidate image static a layout member layout.homes
      (fun _ h => h) s base (layout.offset + offset)
      (fun home hm _ _ => nonHome_separate p candidate image static a noWrap layout member offset slot home hm)
  have homeSame (other : FunctionFrame) (om : other ∈ image.allocation.frames)
      (home : Home) (hm : home ∈ other.homes)
      (allowed : home.register = none ∨ other.function ≠ ir.frame.function) :
      SlotSame s t (homeAddress a other home) := by
    by_cases different : other ≠ layout
    · exact others other om different home.offset (home_is_slot other home hm)
    · have equal := Classical.not_not.mp different
      subst other
      have none : home.register = none := by
        rcases allowed with none | impossible
        · exact none
        · exact False.elim (impossible function)
      rw [same]
      apply registerCode_store_slotSame p candidate image static a layout member layout.homes
        (fun _ h => h) s base (layout.offset + home.offset)
      intro target ht r hr
      apply allocation_local_slot_separate p image.allocation static.allocation a.frames noWrap
        layout member home.offset target.offset (home_is_slot layout home hm) (home_is_slot layout target ht)
      intro equal
      have homesEq := home_offset_unique p image.allocation static.allocation layout member home target hm ht equal
      rw [homesEq, hr] at none
      contradiction
  have descriptorSame (other : FunctionFrame) (om : other ∈ image.allocation.frames)
      (home : DescriptorHome) (hm : home ∈ other.descriptors) :
      SlotSame s t (a.frames + BitVec.ofNat 64 (other.offset + home.baseOffset)) ∧
      SlotSame s t (a.frames + BitVec.ofNat 64 (other.offset + home.lengthOffset)) := by
    by_cases different : other ≠ layout
    · exact ⟨others other om different _ (live_is_slot other _ (live_descriptor other home hm).1),
        others other om different _ (live_is_slot other _ (live_descriptor other home hm).2)⟩
    · have equal := Classical.not_not.mp different
      subst other
      constructor
      all_goals
        apply nonHome
        simp only [nonHomeSlots, List.mem_append, List.mem_flatMap, List.mem_cons, List.not_mem_nil, or_false]
        first
          | exact Or.inl (Or.inl (Or.inl ⟨home, hm, Or.inl rfl⟩))
          | exact Or.inl (Or.inl (Or.inl ⟨home, hm, Or.inr rfl⟩))
  have linkSame (other : FunctionFrame) (om : other ∈ image.allocation.frames) :
      SlotSame s t (a.frames + BitVec.ofNat 64 (other.offset + other.savedLink)) := by
    by_cases different : other ≠ layout
    · exact others other om different _ (live_is_slot other _ (live_link other))
    · have equal := Classical.not_not.mp different
      subst other
      exact nonHome _ (by simp [nonHomeSlots])
  have initializedHomes : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame),
      ∀ other ∈ image.allocation.frames, other.function = frame.function →
      ∀ home ∈ other.homes, SlotInitialized t (homeAddress a other home) := by
    intro frame active other om ofn home hm
    by_cases different : other ≠ layout
    · exact slotSame_initialized s t _ (others other om different home.offset (home_is_slot other home hm))
        (related.homeStorage frame active other om ofn home hm).1
    · have equal := Classical.not_not.mp different
      subst other
      cases register : home.register with
      | none =>
        exact slotSame_initialized s t _ (homeSame layout member home hm (Or.inl register))
          (related.homeStorage frame active layout member ofn home hm).1
      | some r => exact (spilled home hm r register).2
  have publicBytes (region : Showcase.FragmentV1.Region) (rm : region ∈ entryRegions p a) (role : region.role ≠ .frames)
      (addr : Addr) (inside : region.Contains addr) :
      t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr := by
    rw [same]
    apply spill_outside p candidate image static layout member layout.homes (fun _ h => h) s a base addr
    intro home hm _ _ j hj
    exact public_private_ne p a s.entry.machine.mem related.entryContract noWrap _
      (allocation_slot_bound p image.allocation static.allocation layout member home.offset (home_is_slot layout home hm))
      region rm role addr inside j hj
  have host (j : Nat) (hj : j < 10) : SlotSame s t (a.frames + BitVec.ofNat 64 (8*j)) := by
    rw [same]
    apply registerCode_store_slotSame p candidate image static a layout member layout.homes
      (fun _ h => h) s base (8*j)
    intro home hm _ _
    have lower := (static.allocation.2.2.1 layout member).1
    have bound := allocation_slot_bound p image.allocation static.allocation layout member home.offset (home_is_slot layout home hm)
    exact slot_separate a.frames p.entry.frameBytes (8*j) (layout.offset + home.offset) noWrap
      (by omega) bound (Or.inl (by omega))
  have reserved := Word.reserved_execute (registerCode layout false layout.homes) s
    (fun instruction hm => static.placement.2.2.2.2.2.2.2.2.2.2.1 instruction
      (Word.located_member image _ s located instruction hm))
  have tData : DataRel p image a ir t := by
    apply dataRel_spillFrame p candidate image static a ir (withPC s pc) t related homeSame
      descriptorSame linkSame initializedHomes segment.entry publicBytes host ?_ ?_ ?_ ?_
    · intro other om home hm r hr
      exact registers r (allocated_not_scratch p candidate image static other om home hm r hr)
    · exact registers 6 (by decide)
    · simpa only [same, withPC] using reserved.1
    · simpa only [same, withPC] using reserved.2.2
  exact ⟨t, same, segment, tData, fun home hm r hr => (spilled home hm r hr).1, others⟩

#print axioms encoded_spill_data
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
