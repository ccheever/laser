import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.BufferPart
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.SetupStore

/-!
[inferred] Execute both descriptor halves in order, including implicit pool
actuals and explicit forwarded constant aliases. Later length preparation
retains the stored base, prior arguments and spilled caller storage.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — initialize canonical callee buffer descriptors.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem buffer_setup (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (spec : BufferParam) (actual : Name) (buffer : Buffer) (found : ir.frame.buffer actual = .ok buffer)
    (start finish : Nat)
    (window : Window whole (prepareArgument ctx callee (.buffer spec) (.buffer actual)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ home t, descriptor callee spec.name = .ok home ∧
      Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + home.baseOffset)) 8 = buffer.base ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + home.lengthOffset)) 8 = BitVec.ofNat 64 buffer.length ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + home.baseOffset)) ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + home.lengthOffset)) ∧
      (∀ previous ∈ callee.slots, previous ≠ home.baseOffset → previous ≠ home.lengthOffset →
        SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + previous))) ∧
      LiveSlotsSame image a ir s t := by
  obtain ⟨home, baseEnd, baseStored, lengthEnd, homeFound, baseWindow, storeBaseWindow, lengthWindow, storeLengthWindow⟩ :=
    buffer_argument_windows whole ctx callee spec actual start finish window
  have homeMember := (descriptor_lookup callee spec.name home homeFound).1
  have slots := live_descriptor callee home homeMember
  have baseSlot := live_is_slot callee home.baseOffset slots.1
  have lengthSlot := live_is_slot callee home.lengthOffset slots.2
  have different := descriptor_offsets_ne p image.allocation static.allocation callee member home homeMember
  obtain ⟨loadedBase, baseSegment, baseData, basePC, baseValue, baseMemory, baseInit⟩ :=
    buffer_part p candidate image static a ir s ctx context data whole labels all bytes gathered pools resolved
      actual buffer found false start baseEnd baseWindow pc
  obtain ⟨storedBase, baseStoreSegment, storedBaseData, baseStorePC, storedBaseValue, storedBaseInit, baseProtected, baseLive⟩ :=
    store_window p candidate image static a ir loadedBase baseData whole labels all bytes gathered pools resolved
      callee member fresh home.baseOffset baseSlot baseEnd baseStored storeBaseWindow basePC
  obtain ⟨loadedLength, lengthSegment, lengthData, lengthPC, lengthValue, lengthMemory, lengthInit⟩ :=
    buffer_part p candidate image static a ir storedBase ctx context storedBaseData whole labels all bytes gathered pools resolved
      actual buffer found true baseStored lengthEnd lengthWindow baseStorePC
  obtain ⟨t, lengthStoreSegment, tData, tPC, storedLengthValue, storedLengthInit, lengthProtected, lengthLive⟩ :=
    store_window p candidate image static a ir loadedLength lengthData whole labels all bytes gathered pools resolved
      callee member fresh home.lengthOffset lengthSlot lengthEnd finish storeLengthWindow lengthPC
  have baseAfterLoad := slotSame_readOnly storedBase loadedLength
    (a.frames + BitVec.ofNat 64 (callee.offset + home.baseOffset)) lengthMemory lengthInit
  have baseAfterStore := lengthProtected home.baseOffset baseSlot different
  refine ⟨home, t, homeFound, baseSegment.trans (baseStoreSegment.trans (lengthSegment.trans lengthStoreSegment)),
    tData, tPC, ?_, ?_, ?_, storedLengthInit, ?_, ?_⟩
  · exact baseAfterStore.1.trans (baseAfterLoad.1.trans (storedBaseValue.trans baseValue))
  · exact storedLengthValue.trans lengthValue
  · exact slotSame_initialized loadedLength t _ baseAfterStore
      (slotSame_initialized storedBase loadedLength _ baseAfterLoad storedBaseInit)
  · intro previous hp notBase notLength
    exact slotSame_trans s loadedBase t _
      (slotSame_readOnly s loadedBase _ baseMemory baseInit)
      (slotSame_trans loadedBase storedBase t _ (baseProtected previous hp notBase)
        (slotSame_trans storedBase loadedLength t _
          (slotSame_readOnly storedBase loadedLength _ lengthMemory lengthInit)
          (lengthProtected previous hp notLength)))
  · exact liveSlotsSame_trans image a ir s loadedBase t
      (liveSlotsSame_readOnly image a ir s loadedBase baseMemory baseInit)
      (liveSlotsSame_trans image a ir loadedBase storedBase t baseLive
        (liveSlotsSame_trans image a ir storedBase loadedLength t
          (liveSlotsSame_readOnly image a ir storedBase loadedLength lengthMemory lengthInit) lengthLive))

#print axioms buffer_setup
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
