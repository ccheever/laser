/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallBuffer.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedCallBufferPart
import SClean.Split.Values.Source.ScopedCallStoreRegister
import S4Homes.Recipe.CallRows.CallEntry.Buffer

/-!
[inferred] Strengthen actual call-entry storage paths with public scope while
retaining the configured source, allocation and complete home-relation proofs.
-- @ref LLP 0002.003#118-s4-the-route — retain scope through private call setup and callee ingress.
-/
namespace SClean.Split.Values.Source.ScopedCall
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc FragmentV1Machine
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.CallRows S4Homes.Recipe.CallRows.CallEntry
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Frames.CallEntry
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem store_window (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (offset : Nat) (slot : offset ∈ callee.slots) (start finish : Nat)
    (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (FragmentV1Alloc.slot false 0 callee offset) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = s.machine.x 0 ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) ∧
      (∀ previous ∈ callee.slots, previous ≠ offset →
        SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + previous))) ∧
      LiveSlotsSame image a ir s t := by
  obtain ⟨t, segment, data, pc, bits, initialized, same, live, _⟩ :=
    register_store_window scopeFrame codeBase p candidate image static smallFrame smallImage a ir s data whole labels all bytes gathered pools resolved
      callee member fresh 0 (by decide) offset slot start finish window pc
  exact ⟨t, segment, data, pc, bits, initialized, same, live⟩

theorem buffer_setup (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : S4Homes.Context) (context : S4Homes.Recipe.CallRows.ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (spec : BufferParam) (actual : Name) (buffer : Buffer) (found : ir.frame.buffer actual = .ok buffer)
    (start finish : Nat)
    (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (recipePrepareArgument ctx callee (.buffer spec) (.buffer actual)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ home t, descriptor callee spec.name = .ok home ∧
      PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + home.baseOffset)) 8 = buffer.base ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + home.lengthOffset)) 8 = BitVec.ofNat 64 buffer.length ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + home.baseOffset)) ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + home.lengthOffset)) ∧
      (∀ previous ∈ callee.slots, previous ≠ home.baseOffset → previous ≠ home.lengthOffset →
        SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + previous))) ∧
      LiveSlotsSame image a ir s t := by
  obtain ⟨home, baseEnd, baseStored, lengthEnd, homeFound, baseWindow, storeBaseWindow, lengthWindow, storeLengthWindow⟩ :=
    S4Homes.Recipe.CallRows.CallEntry.buffer_argument_windows whole ctx callee spec actual start finish window
  have homeMember := (S4Homes.Recipe.CallRows.CallEntry.descriptor_lookup callee spec.name home homeFound).1
  have slots := live_descriptor callee home homeMember
  have baseSlot := live_is_slot callee home.baseOffset slots.1
  have lengthSlot := live_is_slot callee home.lengthOffset slots.2
  have different := descriptor_offsets_ne p image.allocation static.allocation callee member home homeMember
  obtain ⟨loadedBase, baseSegment, baseData, basePC, baseValue, baseMemory, baseInit⟩ :=
    buffer_part scopeFrame codeBase p candidate image static smallFrame smallImage a ir s ctx context data whole labels all bytes gathered pools resolved
      actual buffer found false start baseEnd baseWindow pc
  obtain ⟨storedBase, baseStoreSegment, storedBaseData, baseStorePC, storedBaseValue, storedBaseInit, baseProtected, baseLive⟩ :=
    store_window scopeFrame codeBase p candidate image static smallFrame smallImage a ir loadedBase baseData whole labels all bytes gathered pools resolved
      callee member fresh home.baseOffset baseSlot baseEnd baseStored storeBaseWindow basePC
  obtain ⟨loadedLength, lengthSegment, lengthData, lengthPC, lengthValue, lengthMemory, lengthInit⟩ :=
    buffer_part scopeFrame codeBase p candidate image static smallFrame smallImage a ir storedBase ctx context storedBaseData whole labels all bytes gathered pools resolved
      actual buffer found true baseStored lengthEnd lengthWindow baseStorePC
  obtain ⟨t, lengthStoreSegment, tData, tPC, storedLengthValue, storedLengthInit, lengthProtected, lengthLive⟩ :=
    store_window scopeFrame codeBase p candidate image static smallFrame smallImage a ir loadedLength lengthData whole labels all bytes gathered pools resolved
      callee member fresh home.lengthOffset lengthSlot lengthEnd finish storeLengthWindow lengthPC
  have baseAfterLoad := slotSame_readOnly storedBase loadedLength
    (a.frames + BitVec.ofNat 64 (callee.offset + home.baseOffset)) lengthMemory lengthInit
  have baseAfterStore := lengthProtected home.baseOffset baseSlot different
  refine ⟨home, t, homeFound, PublicSegments.trans baseSegment (PublicSegments.trans baseStoreSegment (PublicSegments.trans lengthSegment lengthStoreSegment)),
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
theorem buffer_prepared_impl (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : S4Homes.Context) (context : S4Homes.Recipe.CallRows.ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (before after : Prepared) (spec : BufferParam) (actual : Name)
    (source : prepareArg ir.frame before (.buffer spec) (.buffer actual) = .ok after)
    (ready : PreparedBindings image a ir callee before s)
    (descriptors : PreparedDescriptors a callee before s) (start finish : Nat)
    (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (recipePrepareArgument ctx callee (.buffer spec) (.buffer actual)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      PreparedBindings image a ir callee after t ∧ PreparedDescriptors a callee after t ∧
      LiveSlotsSame image a ir s t := by
  cases argumentTransfer ir.frame before after (.buffer spec) (.buffer actual) source with
  | buffer _ _ buffer sourceBuffer layout writable unreserved unshared unsupplied =>
    obtain ⟨home, t, homeFound, segment, tData, tPC, base, length, baseInit, lengthInit, preserved, live⟩ :=
      buffer_setup scopeFrame codeBase p candidate image static smallFrame smallImage a ir s ctx context data whole labels all bytes gathered pools resolved
        callee member fresh spec actual buffer sourceBuffer start finish window pc
    have homeFacts := S4Homes.Recipe.CallRows.CallEntry.descriptor_lookup callee spec.name home homeFound
    refine ⟨t, segment, tData, tPC, ?_, ?_, live⟩
    · intro binding bindingMember supplied
      apply ReadyBinding.transport image a ir callee before.state before.state s t binding
        (ready binding bindingMember supplied) rfl
      intro scalar scalarMember name
      have different := home_descriptor_ne p image.allocation static.allocation callee member scalar scalarMember home homeFacts.1
      exact preserved scalar.offset (home_is_slot callee scalar scalarMember) different.1 different.2
    · intro actualBuffer bufferMember
      rcases List.mem_append.mp bufferMember with previous | added
      · have differentName : actualBuffer.name ≠ spec.name := by
          intro equal
          have absent := List.any_eq_false.mp unsupplied actualBuffer previous
          apply absent
          simp only [equal, beq_self_eq_true]
        apply ReadyDescriptor.transport a callee s t actualBuffer (descriptors actualBuffer previous)
        intro older olderMember olderName
        have different : older.name ≠ home.name := by rw [olderName, homeFacts.2]; exact differentName
        constructor
        · apply preserved older.baseOffset (live_is_slot callee _ (live_descriptor callee older olderMember).1)
          · exact descriptor_slots_ne p image.allocation static.allocation callee member older home olderMember homeFacts.1
              different _ _ (by simp) (by simp)
          · exact descriptor_slots_ne p image.allocation static.allocation callee member older home olderMember homeFacts.1
              different _ _ (by simp) (by simp)
        · apply preserved older.lengthOffset (live_is_slot callee _ (live_descriptor callee older olderMember).2)
          · exact descriptor_slots_ne p image.allocation static.allocation callee member older home olderMember homeFacts.1
              different _ _ (by simp) (by simp)
          · exact descriptor_slots_ne p image.allocation static.allocation callee member older home olderMember homeFacts.1
              different _ _ (by simp) (by simp)
      · have equal := List.mem_singleton.mp added
        subst actualBuffer
        exact ⟨home, homeFacts.1, homeFacts.2, base, length, baseInit, lengthInit⟩

#print axioms buffer_prepared_impl
end SClean.Split.Values.Source.ScopedCall
