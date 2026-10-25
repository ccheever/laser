import Validator.Lower.FragmentV1.Simulation.Frames.MemoryFrame

/-!
[inferred] Localized live-slot agreement transports descriptors, saved return
links, and suspended structural call contexts. Evaluation and result slots
are deliberately absent from the live storage footprint.
-- @ref LLP 0002.003#34-producers — preserve suspended metadata while preparing another static frame.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem live_descriptor (layout : FunctionFrame) (home : DescriptorHome)
    (member : home ∈ layout.descriptors) :
    home.baseOffset ∈ liveSlots layout ∧ home.lengthOffset ∈ liveSlots layout := by
  simp only [liveSlots, List.mem_append, List.mem_flatMap, List.mem_cons, List.not_mem_nil, or_false]
  exact ⟨Or.inl (Or.inr ⟨home, member, Or.inl rfl⟩),
    Or.inl (Or.inr ⟨home, member, Or.inr rfl⟩)⟩

theorem descriptorRel_memoryFrame (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (same : LiveSlotsSame image a ir s t)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (function : layout.function = frame.function) (related : DescriptorRel a frame layout s) :
    DescriptorRel a frame layout t := by
  intro buffer hb role known
  obtain ⟨home, hm, name, baseValue, lengthValue, baseInitialized, lengthInitialized⟩ := related buffer hb role known
  have slots := live_descriptor layout home hm
  have base : SlotSame s t ((a.frames + BitVec.ofNat 64 layout.offset) + BitVec.ofNat 64 home.baseOffset) := by
    simpa only [BitVec.add_assoc, ← BitVec.ofNat_add] using same frame active layout member function home.baseOffset slots.1
  have length : SlotSame s t ((a.frames + BitVec.ofNat 64 layout.offset) + BitVec.ofNat 64 home.lengthOffset) := by
    simpa only [BitVec.add_assoc, ← BitVec.ofNat_add] using same frame active layout member function home.lengthOffset slots.2
  exact ⟨home, hm, name, base.1.trans baseValue, length.1.trans lengthValue,
    slotSame_initialized s t _ base baseInitialized, slotSame_initialized s t _ length lengthInitialized⟩

theorem savedLinks_memoryFrame (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (same : LiveSlotsSame image a ir s t) (entry : t.entry = s.entry)
    (frames : List Frame) (callers : List Caller)
    (subset : ∀ frame ∈ frames, frame ∈ ir.frame :: ir.callers.map (·.frame))
    (related : SavedLinkRel p image a s frames callers) : SavedLinkRel p image a t frames callers := by
  induction frames generalizing callers with
  | nil => cases callers <;> cases related
  | cons frame frames ih =>
    cases callers with
    | nil =>
      cases frames with
      | nil =>
        obtain ⟨root, layout, hl, function, initialized, value⟩ := related
        have slot := same frame (subset frame (by simp)) layout hl function layout.savedLink (live_link layout)
        refine ⟨root, layout, hl, function, slotSame_initialized s t _ slot initialized, ?_⟩
        rw [entry]
        exact slot.1.trans value
      | cons next rest => cases related
    | cons caller rest =>
      cases frames
      all_goals
        obtain ⟨head, tail⟩ := related
        refine ⟨?_, ih rest (fun older ho => subset older (List.mem_cons_of_mem _ ho)) tail⟩
        obtain ⟨layout, hl, function, initialized, site, hs, callerName, calleeName, continuation, value⟩ := head
        have slot := same frame (subset frame (by simp)) layout hl function layout.savedLink (live_link layout)
        exact ⟨layout, hl, function, slotSame_initialized s t _ slot initialized,
          site, hs, callerName, calleeName, continuation, slot.1.trans value⟩

theorem suspended_memoryFrame (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (same : LiveSlotsSame image a ir s t)
    (callee : Frame) (active : callee ∈ ir.frame :: ir.callers.map (·.frame)) (callers : List Caller)
    (subset : ∀ caller ∈ callers, caller ∈ ir.callers)
    (related : ControlContext.Suspended p image a s.machine.mem s.initialized callee.function callers) :
    ControlContext.Suspended p image a t.machine.mem t.initialized callee.function callers := by
  induction callers generalizing callee with
  | nil => trivial
  | cons caller rest ih =>
    obtain ⟨fn, lookup, source, hs, destinations, args, location, call, dest, tail, site, older⟩ := related
    obtain ⟨boundary, hb, callerName, calleeName, path, continuation,
      layout, hl, function, initialized, value⟩ := site
    have slot := same callee active layout hl function layout.savedLink (live_link layout)
    have callerActive : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
      List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, subset caller (by simp), rfl⟩)
    exact ⟨fn, lookup, source, hs, destinations, args, location, call, dest, tail,
      ⟨boundary, hb, callerName, calleeName, path, continuation, layout, hl, function,
        slotSame_initialized s t _ slot initialized, slot.1.trans value⟩,
      ih caller.frame callerActive (fun older ho => subset older (by simp [ho])) older⟩

#print axioms descriptorRel_memoryFrame
#print axioms savedLinks_memoryFrame
#print axioms suspended_memoryFrame

end Validator.Lower.FragmentV1.Simulation.Frames
