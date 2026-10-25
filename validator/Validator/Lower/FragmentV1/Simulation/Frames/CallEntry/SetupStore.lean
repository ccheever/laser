import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.SetupFrame

/-!
[inferred] Full eight-byte stores into a fresh callee preserve every live
caller slot and every other prepared callee slot. Descriptor halves occupy
distinct checked slots, including when their source buffer is immutable.
-- @ref LLP 0002.003#34-producers — compose actual parameter-slot stores with precise byte frames.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

theorem slotSame_readOnly (s t : FragmentV1Machine.State) (addr : Addr)
    (memory : t.machine.mem = s.machine.mem) (initialized : t.initialized = s.initialized) :
    SlotSame s t addr :=
  ⟨congrArg (fun mem : Mem => mem.readLE addr 8) memory, fun j hj => congrFun initialized _⟩

theorem descriptor_offsets_ne (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (layout : FunctionFrame) (member : layout ∈ allocation.frames)
    (home : DescriptorHome) (hm : home ∈ layout.descriptors) : home.baseOffset ≠ home.lengthOffset := by
  have checked := (valid.2.2.1 layout member).2.2.2.2.2.2.1
  have first := (List.pairwise_append.mp checked).1
  have second := (List.pairwise_append.mp first).1
  have third := (List.pairwise_append.mp second).1
  have descriptors := (List.pairwise_append.mp third).2.1
  have pair := (List.pairwise_flatMap.mp descriptors).1 home hm
  have separate := (List.pairwise_cons.mp pair).1 home.lengthOffset (by simp)
  intro same
  rw [same] at separate
  rcases separate with before | after <;> omega

theorem store_window (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (offset : Nat) (slot : offset ∈ callee.slots) (start finish : Nat)
    (window : Window whole (Certificate.slot false 0 callee offset) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = s.machine.x 0 ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) ∧
      (∀ previous ∈ callee.slots, previous ≠ offset →
        SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + previous))) ∧
      LiveSlotsSame image a ir s t := by
  have slice := window_resolved p candidate image static whole labels all bytes gathered pools resolved _ start finish window
  obtain ⟨finishAt, aligned, _, instructions⟩ := Expressions.ActionSlice.code image _ start finish _
    (action_memoryAt false .x 0 6 (callee.offset + offset))
    (Expressions.ActionSliceAt.forget image labels all _ _ _ slice)
  obtain ⟨ghostPC, original⟩ := data
  have located := Expressions.located_slice image a s start _ (compactMemoryAt_linear _ _ _ _ _)
    instructions aligned original.snapshot.1 pc
  obtain ⟨t, same, segment, tData, stored, initialized⟩ := encoded_argument_store p candidate image static a ir s
    ⟨ghostPC, original⟩ callee member fresh offset slot located
  refine ⟨t, segment, tData, ?_, stored, initialized, ?_, ?_⟩
  · rw [same, Word.execute_machine, linear_pc _ _ (compactMemoryAt_linear _ _ _ _ _), pc, finishAt]
    rw [BitVec.ofNat_add, BitVec.add_assoc]
  · intro previous hp different
    rw [same]
    exact store_slotSame a s 0 _ _ original.frameBase (by decide)
      (allocation_local_slot_separate p image.allocation static.allocation a.frames original.artifactEntry.frameNoWrap
        callee member previous offset hp slot different)
  · rw [same]
    exact argument_store_liveSlotsSame p candidate image static a ir s ⟨ghostPC, original⟩
      callee member fresh offset slot 0 (by decide)

end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
