import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.SetupStore

/-!
[inferred] The saved-link store uses x30 rather than the argument scratch.
The same checked private-slot framing applies to either source register.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — execute callee link capture without changing caller storage.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

theorem encoded_register_store (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (rt : Fin 31) (nonScratch : rt ≠ 17) (offset : Nat) (slot : offset ∈ callee.slots)
    (located : Word.Located image (compactMemoryAt false .x rt 6 (callee.offset + offset)) s) :
    ∃ t, t = Word.execute (compactMemoryAt false .x rt 6 (callee.offset + offset)) s ∧
      Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = s.machine.x rt ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) := by
  obtain ⟨pc, related⟩ := data
  have base : s.machine.x 6 = a.frames := related.frameBase
  have noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64 := related.artifactEntry.frameNoWrap
  have region : frameRegion p a ∈ s.entry.regions := by
    rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact privateFrameRegion_mem p a
  have bound := allocation_slot_bound p image.allocation static.allocation callee member offset slot
  let code := compactMemoryAt false .x rt 6 (callee.offset + offset)
  let t := Word.execute code s
  have publicBytes (r : Showcase.FragmentV1.Region) (hr : r ∈ entryRegions p a) (role : r.role ≠ .frames)
      (addr : Addr) (inside : r.Contains addr) : t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr :=
    compactStore_outside s rt 6 _ (by decide) nonScratch addr
      (fun j hj => by simpa only [base] using (public_private_ne p a s.entry.machine.mem related.entryContract
        noWrap _ bound r hr role addr inside j hj))
  have same : LiveSlotsSame image a ir s t := by
    intro frame active layout hl function protectedOffset hp
    apply store_slotSame a s rt _ (layout.offset + protectedOffset) base nonScratch
    apply allocation_slot_separate p image.allocation static.allocation a.frames noWrap
      layout callee hl member ?_ protectedOffset offset (live_is_slot layout protectedOffset hp) slot
    intro equal
    exact fresh frame active ((congrArg FunctionFrame.function equal.symm).trans function)
  have reserved := Word.reserved_execute code s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s located i hi))
  refine ⟨t, rfl, ⟨code, rfl, located, compactSlot_safe p a s rt _ false base region noWrap bound (by simp)⟩,
    ?_, ?_, ?_⟩
  · apply dataRel_memoryFrame p candidate image static a ir (withPC s pc) t related same (Word.execute_entry code s)
      (placed_of_public_agreement p image a ir (withPC s pc) t related
        (fun r hr role addr inside => (publicBytes r hr role addr inside).1)) publicBytes ?_ ?_
      reserved.2.1 reserved.1 reserved.2.2
    · intro j hj
      apply store_slotSame a s rt _ (8*j) base nonScratch
      have lower : 80 ≤ callee.offset := (static.allocation.2.2.1 callee member).1
      exact slot_separate a.frames p.entry.frameBytes (8*j) (callee.offset+offset) noWrap
        (by omega) bound (Or.inl (by omega))
    · intro layout hl home hm r hr
      have bounds := (allocated_register_bounds p image.allocation static.allocation layout hl home hm r hr).1
      have scratch : r ≠ (17 : Fin 31) := by
        intro equal
        have val := congrArg Fin.val equal
        change r.val = 17 at val
        omega
      rw [Word.execute_machine]
      exact compactMemoryAt_store_other s.machine .x rt 6 r _ (by decide) scratch
  · rw [Word.execute_machine, compactMemoryAt_store _ _ _ _ _ (by decide) (by decide) nonScratch, base]
    exact readLE_writeLE _ _ 8 _ (by decide)
  · simpa only [base] using compactMemoryAt_initializes s rt 6 (callee.offset + offset) (by decide)

theorem register_store_window (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (whole : Certificate.BuildState) (labels all : Certificate.Labels) (bytes : Nat)
    (gathered : Certificate.gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : Certificate.withPools labels image.poolOffsets = .ok all)
    (resolved : Certificate.resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (rt : Fin 31) (nonScratch : rt ≠ 17) (offset : Nat) (slot : offset ∈ callee.slots) (start finish : Nat)
    (window : Window whole (Certificate.slot false rt callee offset) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = s.machine.x rt ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) ∧
      (∀ previous ∈ callee.slots, previous ≠ offset →
        SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + previous))) ∧
      LiveSlotsSame image a ir s t ∧ (∀ r : Fin 31, r ≠ 17 → t.machine.x r = s.machine.x r) := by
  have slice := window_resolved p candidate image static whole labels all bytes gathered pools resolved _ start finish window
  obtain ⟨finishAt, aligned, _, instructions⟩ := Expressions.ActionSlice.code image _ start finish _
    (action_memoryAt false .x rt 6 (callee.offset + offset)) slice.forget
  obtain ⟨ghostPC, original⟩ := data
  have located := Expressions.located_slice image a s start _ (compactMemoryAt_linear _ _ _ _ _)
    instructions aligned original.snapshot.1 pc
  obtain ⟨t, same, segment, tData, stored, initialized⟩ := encoded_register_store p candidate image static a ir s
    ⟨ghostPC, original⟩ callee member fresh rt nonScratch offset slot located
  refine ⟨t, segment, tData, ?_, stored, initialized, ?_, ?_, ?_⟩
  · rw [same, Word.execute_machine, linear_pc _ _ (compactMemoryAt_linear _ _ _ _ _), pc, finishAt]
    rw [BitVec.ofNat_add, BitVec.add_assoc]
  · intro previous hp different
    rw [same]
    exact store_slotSame a s rt _ _ original.frameBase nonScratch
      (allocation_local_slot_separate p image.allocation static.allocation a.frames original.artifactEntry.frameNoWrap
        callee member previous offset hp slot different)
  · rw [same]
    exact argument_store_liveSlotsSame p candidate image static a ir s ⟨ghostPC, original⟩
      callee member fresh offset slot rt nonScratch
  · intro r different
    rw [same, Word.execute_machine]
    exact compactMemoryAt_store_other s.machine .x rt 6 r _ (by decide) different

#print axioms encoded_register_store
#print axioms register_store_window
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
