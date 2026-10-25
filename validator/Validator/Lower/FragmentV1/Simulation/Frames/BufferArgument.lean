import Validator.Lower.FragmentV1.Simulation.Frames.InoutArgument

/-!
[inferred] Descriptor arguments copy the base and length as separate full
slots. Neither copy changes the caller data relation; the second preserves
the first and every previously prepared callee slot.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — copy buffer descriptors through real compact loads and stores.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false

theorem encoded_scratch_load (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (offset : Nat) (bound : offset + 8 ≤ p.entry.frameBytes)
    (initialized : SlotInitialized s (a.frames + BitVec.ofNat 64 offset))
    (located : Word.Located image (compactMemoryAt true .x 0 6 offset) s) :
    ∃ t, t = Word.execute (compactMemoryAt true .x 0 6 offset) s ∧ Word.Segment image s t ∧
      DataRel p image a ir t ∧ t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized ∧
      t.machine.x 0 = s.machine.mem.readLE (a.frames + BitVec.ofNat 64 offset) 8 := by
  obtain ⟨pc, related⟩ := data
  have base : s.machine.x 6 = a.frames := related.frameBase
  let code := compactMemoryAt true .x 0 6 offset
  have memory : (Word.execute code s).machine.mem = s.machine.mem := by
    rw [Word.execute_machine]
    exact compactMemoryAt_load_mem _ _ _ _ _ (by decide)
  have init := execute_no_stores code s (compactLoad_no_stores 0 6 offset)
  have reserved := Word.reserved_execute code s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s located i hi))
  refine ⟨Word.execute code s, rfl, ⟨_, rfl, located, ?_⟩, ?_, memory, init, ?_⟩
  · refine compactSlot_safe p a s 0 offset true base ?_ related.artifactEntry.frameNoWrap bound (fun _ => initialized)
    rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact privateFrameRegion_mem p a
  · apply dataRel_readOnly p image a ir (withPC s pc) _ related memory init (Word.execute_entry code s)
      ?_ reserved.2.1 reserved.1 reserved.2.2
    intro frame hf home hh r hr
    have bounds := (allocated_register_bounds p image.allocation static.allocation frame hf home hh r hr).1
    have nonzero : r ≠ (0 : Fin 31) := by
      intro equal
      have val := congrArg Fin.val equal
      change r.val = 0 at val
      omega
    have scratch : r ≠ (17 : Fin 31) := by
      intro equal
      have val := congrArg Fin.val equal
      change r.val = 17 at val
      omega
    rw [Word.execute_machine]
    exact compactMemoryAt_load_other _ _ _ _ _ _ (by decide) nonzero scratch
  · rw [Word.execute_machine]
    simpa only [base, Arm64.Size.bytes, BitVec.setWidth_eq] using compactMemoryAt_load s.machine .x 0 6 offset (by decide) (by decide)

theorem encoded_slot_copy (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (source : Nat) (bound : source + 8 ≤ p.entry.frameBytes)
    (initialized : SlotInitialized s (a.frames + BitVec.ofNat 64 source))
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (offset : Nat) (slot : offset ∈ callee.slots)
    (located : Word.Located image (copySlot (callee.offset + offset) source) s) :
    ∃ t, t = Word.execute (copySlot (callee.offset + offset) source) s ∧ Word.Segment image s t ∧
      DataRel p image a ir t ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 =
        s.machine.mem.readLE (a.frames + BitVec.ofNat 64 source) 8 ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) ∧
      ∀ previous, SlotSeparate a.frames previous (callee.offset + offset) →
        SlotSame s t (a.frames + BitVec.ofNat 64 previous) := by
  have parts := (Word.located_append image (compactMemoryAt true .x 0 6 source)
    (compactMemoryAt false .x 0 6 (callee.offset + offset)) s).mp located
  obtain ⟨middle, sameMiddle, loadSegment, middleData, memory, init, value⟩ :=
    encoded_scratch_load p candidate image static a ir s data source bound initialized parts.1
  have storeLocated : Word.Located image (compactMemoryAt false .x 0 6 (callee.offset + offset)) middle := by
    simpa only [sameMiddle] using parts.2
  obtain ⟨t, same, storeSegment, storedData, stored, targetInitialized⟩ :=
    encoded_argument_store p candidate image static a ir middle middleData callee member fresh offset slot storeLocated
  refine ⟨t, ?_, loadSegment.trans storeSegment, storedData, stored.trans value, targetInitialized, ?_⟩
  · rw [same, sameMiddle, copySlot, Word.execute_append]
  · intro previous separate
    have base : middle.machine.x 6 = a.frames := by obtain ⟨_, h⟩ := middleData; exact h.frameBase
    have before : SlotSame s middle (a.frames + BitVec.ofNat 64 previous) :=
      ⟨congrArg (fun m : Mem => m.readLE _ 8) memory, fun j hj => congrFun init _⟩
    have after : SlotSame middle t (a.frames + BitVec.ofNat 64 previous) := by
      rw [same]
      exact store_slotSame a middle 0 _ _ base (by decide) separate
    exact slotSame_trans s middle t _ before after

theorem encoded_descriptor_argument (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (source callee : FunctionFrame)
    (sourceMember : source ∈ image.allocation.frames) (sourceFunction : source.function = ir.frame.function)
    (sourceBase sourceLength : Nat) (sb : sourceBase ∈ source.slots) (sl : sourceLength ∈ source.slots)
    (baseInitialized : SlotInitialized s (a.frames + BitVec.ofNat 64 (source.offset + sourceBase)))
    (lengthInitialized : SlotInitialized s (a.frames + BitVec.ofNat 64 (source.offset + sourceLength)))
    (calleeMember : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (targetBase targetLength : Nat) (tb : targetBase ∈ callee.slots) (tl : targetLength ∈ callee.slots)
    (different : targetBase ≠ targetLength)
    (located : Word.Located image (copySlot (callee.offset + targetBase) (source.offset + sourceBase) ++
      copySlot (callee.offset + targetLength) (source.offset + sourceLength)) s) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + targetBase)) 8 =
        s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (source.offset + sourceBase)) 8 ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + targetLength)) 8 =
        s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (source.offset + sourceLength)) 8 ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + targetBase)) ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + targetLength)) ∧
      ∀ previous ∈ callee.slots, previous ≠ targetBase → previous ≠ targetLength →
        SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + previous)) := by
  have parts := (Word.located_append image _ _ s).mp located
  obtain ⟨pc, original⟩ := data
  have noWrap := original.artifactEntry.frameNoWrap
  obtain ⟨middle, sameMiddle, baseSegment, middleData, baseValue, baseInit, preservedBase⟩ :=
    encoded_slot_copy p candidate image static a ir s ⟨pc, original⟩ (source.offset + sourceBase)
      (allocation_slot_bound p image.allocation static.allocation source sourceMember sourceBase sb)
      baseInitialized callee calleeMember fresh targetBase tb parts.1
  have sourceDifferent : source ≠ callee := by
    intro same
    exact fresh ir.frame (by simp) ((congrArg FunctionFrame.function same.symm).trans sourceFunction)
  have sourcePreserved := preservedBase (source.offset + sourceLength)
    (allocation_slot_separate p image.allocation static.allocation a.frames noWrap source callee
      sourceMember calleeMember sourceDifferent sourceLength targetBase sl tb)
  have lengthLocated : Word.Located image (copySlot (callee.offset + targetLength) (source.offset + sourceLength)) middle := by
    simpa only [sameMiddle] using parts.2
  obtain ⟨t, _, lengthSegment, resultData, lengthValue, lengthInit, preservedLength⟩ :=
    encoded_slot_copy p candidate image static a ir middle middleData (source.offset + sourceLength)
      (allocation_slot_bound p image.allocation static.allocation source sourceMember sourceLength sl)
      (slotSame_initialized s middle _ sourcePreserved lengthInitialized)
      callee calleeMember fresh targetLength tl lengthLocated
  have basePreserved := preservedLength (callee.offset + targetBase)
    (allocation_local_slot_separate p image.allocation static.allocation a.frames noWrap
      callee calleeMember targetBase targetLength tb tl different)
  refine ⟨t, baseSegment.trans lengthSegment, resultData, basePreserved.1.trans baseValue,
    lengthValue.trans sourcePreserved.1, slotSame_initialized middle t _ basePreserved baseInit, lengthInit, ?_⟩
  intro previous hp notBase notLength
  exact slotSame_trans s middle t _
    (preservedBase (callee.offset + previous) (allocation_local_slot_separate p image.allocation static.allocation a.frames noWrap
      callee calleeMember previous targetBase hp tb notBase))
    (preservedLength (callee.offset + previous) (allocation_local_slot_separate p image.allocation static.allocation a.frames noWrap
      callee calleeMember previous targetLength hp tl notLength))

#print axioms encoded_slot_copy
#print axioms encoded_descriptor_argument

end Validator.Lower.FragmentV1.Simulation.Frames
