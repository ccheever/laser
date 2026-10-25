import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.StoreGeometry

/-!
[inferred] A cell home write preserves metadata using agreement only on
descriptor and link slots, even when an ordinary live home changes.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve suspended callers and saved links across result assignments.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

def LinkSlotsSame (image : Image) (a : EntryInput) (s t : FragmentV1Machine.State) : Prop :=
  ∀ layout ∈ image.allocation.frames,
    SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink))

theorem linkSlotsSame_of_except (p : Program) (image : Image) (valid : AllocationValid p image.allocation)
    (a : EntryInput) (owner : FunctionFrame) (ownerMember : owner ∈ image.allocation.frames)
    (home : Home) (homeMember : home ∈ owner.homes) (s t : FragmentV1Machine.State)
    (same : SlotsExcept image.allocation a owner home s t) : LinkSlotsSame image a s t := by
  intro layout member
  apply nonHome_slotSame p image.allocation valid a owner ownerMember home homeMember s t same layout member
  simp [nonHomeSlots]

theorem savedLinks_linkSlots (p : Program) (image : Image) (a : EntryInput) (s t : FragmentV1Machine.State)
    (same : LinkSlotsSame image a s t) (entry : t.entry = s.entry)
    (frames : List Frame) (callers : List Caller) (links : SavedLinkRel p image a s frames callers) :
    SavedLinkRel p image a t frames callers := by
  induction frames generalizing callers with
  | nil => cases callers <;> cases links
  | cons frame frames ih =>
    cases callers with
    | nil =>
      cases frames with
      | nil =>
        obtain ⟨root, layout, member, function, initialized, value⟩ := links
        have slot := same layout member
        exact ⟨root, layout, member, function, slotSame_initialized s t _ slot initialized,
          entry.symm ▸ slot.1.trans value⟩
      | cons next rest => cases links
    | cons caller rest =>
      cases frames
      all_goals
        obtain ⟨head, tail⟩ := links
        refine ⟨?_, ih rest tail⟩
        obtain ⟨layout, member, function, initialized, site, siteMember, callerName, calleeName, continuation, value⟩ := head
        have slot := same layout member
        exact ⟨layout, member, function, slotSame_initialized s t _ slot initialized,
          site, siteMember, callerName, calleeName, continuation, slot.1.trans value⟩

theorem suspended_linkSlots (p : Program) (image : Image) (a : EntryInput) (s t : FragmentV1Machine.State)
    (same : LinkSlotsSame image a s t) (callee : Name) (callers : List Caller)
    (suspended : ControlContext.Suspended p image a s.machine.mem s.initialized callee callers) :
    ControlContext.Suspended p image a t.machine.mem t.initialized callee callers := by
  induction callers generalizing callee with
  | nil => trivial
  | cons caller rest ih =>
    obtain ⟨fn, lookup, source, member, destinations, args, location, call, dest, tail, saved, older⟩ := suspended
    obtain ⟨site, siteMember, callerName, calleeName, path, continuation,
      layout, layoutMember, function, initialized, value⟩ := saved
    have slot := same layout layoutMember
    exact ⟨fn, lookup, source, member, destinations, args, location, call, dest, tail,
      ⟨site, siteMember, callerName, calleeName, path, continuation, layout, layoutMember, function,
        slotSame_initialized s t _ slot initialized, slot.1.trans value⟩,
      ih caller.frame.function older⟩

theorem descriptorRel_slotsExcept (p : Program) (image : Image) (valid : AllocationValid p image.allocation)
    (a : EntryInput) (owner : FunctionFrame) (ownerMember : owner ∈ image.allocation.frames)
    (home : Home) (homeMember : home ∈ owner.homes) (s t : FragmentV1Machine.State)
    (same : SlotsExcept image.allocation a owner home s t)
    (frame : Frame) (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (descriptors : DescriptorRel a frame layout s) : DescriptorRel a frame layout t := by
  intro buffer bufferMember role known
  obtain ⟨descriptor, descriptorMember, name, base, length, baseInit, lengthInit⟩ :=
    descriptors buffer bufferMember role known
  have offsets : descriptor.baseOffset ∈ nonHomeSlots layout ∧ descriptor.lengthOffset ∈ nonHomeSlots layout := by
    simp only [nonHomeSlots, List.mem_append, List.mem_flatMap, List.mem_cons, List.not_mem_nil, or_false]
    exact ⟨Or.inl (Or.inl (Or.inl ⟨descriptor, descriptorMember, Or.inl rfl⟩)),
      Or.inl (Or.inl (Or.inl ⟨descriptor, descriptorMember, Or.inr rfl⟩))⟩
  have baseSame := nonHome_slotSame p image.allocation valid a owner ownerMember home homeMember s t same
    layout member descriptor.baseOffset offsets.1
  have lengthSame := nonHome_slotSame p image.allocation valid a owner ownerMember home homeMember s t same
    layout member descriptor.lengthOffset offsets.2
  have baseSame' : SlotSame s t ((a.frames + BitVec.ofNat 64 layout.offset) + BitVec.ofNat 64 descriptor.baseOffset) := by
    simpa only [BitVec.add_assoc, ← BitVec.ofNat_add] using baseSame
  have lengthSame' : SlotSame s t ((a.frames + BitVec.ofNat 64 layout.offset) + BitVec.ofNat 64 descriptor.lengthOffset) := by
    simpa only [BitVec.add_assoc, ← BitVec.ofNat_add] using lengthSame
  exact ⟨descriptor, descriptorMember, name, baseSame'.1.trans base, lengthSame'.1.trans length,
    slotSame_initialized s t _ baseSame' baseInit, slotSame_initialized s t _ lengthSame' lengthInit⟩

#print axioms descriptorRel_slotsExcept
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
