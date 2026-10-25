import Validator.Lower.FragmentV1.Simulation.Frames.Split

/-!
[inferred] Return preparation may move the actual PC away from DataRel's
ghost control point. Egress uses the located actual PC and retains the ghost
only for the unchanged source configuration.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — execute the callee's own saved-link return before reactivating its caller.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false

theorem encoded_nestedReturn_data (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames)
    (initialized : SlotInitialized s (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)))
    (target : Addr) (value : s.machine.mem.readLE
      (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)) 8 = target)
    (before after : List Arm64.Instr)
    (instructions : image.intentions = before ++ nestedReturn layout ++ after)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length)) :
    Word.Segment image s (Word.execute (nestedReturn layout) s) ∧
      (Word.execute (nestedReturn layout) s).machine.pc = target ∧
      DataRel p image a ir (Word.execute (nestedReturn layout) s) ∧
      (Word.execute (nestedReturn layout) s).machine.mem = s.machine.mem ∧
      (Word.execute (nestedReturn layout) s).initialized = s.initialized := by
  obtain ⟨ghost, related⟩ := data
  have snapshot : s.entry.input = a := related.snapshot.1
  have regions : s.entry.regions = entryRegions p a := related.snapshot.2
  have base : s.machine.x 6 = a.frames := related.frameBase
  have located := located_nestedReturn image s layout before after instructions
    (by simpa only [snapshot] using pc)
  have reserved := Word.reserved_execute (nestedReturn layout) s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image _ s located i hi))
  have memory : (Word.execute (nestedReturn layout) s).machine.mem = s.machine.mem := by
    rw [Word.execute_machine]
    exact nestedReturn_mem layout s.machine
  have init := nestedReturn_initialized layout s
  refine ⟨⟨_, rfl, located, ?_⟩, ?_, ?_, memory, init⟩
  · apply (Word.safe_append _ _ s).mpr
    refine ⟨compactSlot_safe p a s 30 _ true related.frameBase ?_
      related.artifactEntry.frameNoWrap
      (allocation_slot_bound p image.allocation static.allocation layout member layout.savedLink ?_)
      (fun _ => initialized), Word.safe_of_no_access _ _ ?_⟩
    · rw [regions]
      exact privateFrameRegion_mem p a
    · simp [FunctionFrame.slots]
    · intro i hi state
      have eq := List.mem_singleton.mp hi
      subst i
      rfl
  · rw [Word.execute_machine, nestedReturn_pc, base, value]
  · apply dataRel_readOnly p image a ir (withPC s ghost) _ related memory init
      (Word.execute_entry _ _) ?_ reserved.2.1 reserved.1 reserved.2.2
    intro frame hf home hh r hr
    have bounds := (allocated_register_bounds p image.allocation static.allocation frame hf home hh r hr).1
    have link : r ≠ (30 : Fin 31) := by
      intro eq
      have eqv := congrArg Fin.val eq
      change r.val = 30 at eqv
      omega
    have scratch : r ≠ (17 : Fin 31) := by
      intro eq
      have eqv := congrArg Fin.val eq
      change r.val = 17 at eqv
      omega
    rw [Word.execute_machine]
    exact nestedReturn_other layout s.machine r link scratch

/-- The site comes from the full suspended call, including its path and
destinations; the weaker saved-link projection alone would lose those facts. -/
theorem ready_saved_return (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (ready : ReturnReady p image a ir next s) :
    ∃ values layout before after caller rest fn source destinations args location site,
      DataRel p image a ir s ∧
      returnValues ir values = .ok (.next next) ∧
      ir.callers = caller :: rest ∧
      p.function caller.frame.function = .ok fn ∧
      source ∈ ControlContext.function fn ∧
      source.source = .statement (.call destinations ir.frame.function args location) ∧
      caller.destinations = destinations ∧ caller.rest.map ControlContext.point = source.tail ∧
      site ∈ image.calls ∧ site.caller = caller.frame.function ∧ site.callee = ir.frame.function ∧
      site.path = source.path ∧ site.continuation = source.tail.headD .endFunction ∧
      layout ∈ image.allocation.frames ∧ layout.function = ir.frame.function ∧
      ResultSlots a layout values s ∧
      image.intentions = before ++ nestedReturn layout ++ after ∧
      s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length) ∧
      SlotInitialized s (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)) ∧
      s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)) 8 =
        a.imageBase + BitVec.ofNat 64 site.returnByte := by
  obtain ⟨values, layout, before, after, data, returned, member, function, slots, code, pc⟩ := ready
  obtain ⟨caller, rest, callers, _⟩ := returnValues_next ir next values returned
  obtain ⟨ghost, related⟩ := data
  have suspended := related.suspendedControl
  rw [callers] at suspended
  obtain ⟨fn, lookup, source, sourceMember, destinations, args, location,
    call, destinationsEq, tailEq, saved, _⟩ := suspended
  obtain ⟨site, siteMember, siteCaller, siteCallee, path, continuation,
    savedLayout, savedMember, savedFunction, initialized, value⟩ := saved
  have same := layout_unique p candidate image static savedLayout layout savedMember member
    (savedFunction.trans function.symm)
  subst savedLayout
  exact ⟨values, layout, before, after, caller, rest, fn, source, destinations, args, location,
    site, ⟨ghost, related⟩, returned, callers, lookup, sourceMember, call, destinationsEq, tailEq,
    siteMember, siteCaller, siteCallee, path, continuation, member, function, slots, code, pc,
    initialized, value⟩

#print axioms encoded_nestedReturn_data
#print axioms ready_saved_return
end Validator.Lower.FragmentV1.Simulation.Frames
