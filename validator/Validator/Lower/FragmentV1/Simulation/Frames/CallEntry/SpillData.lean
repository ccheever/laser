import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.BindingFrame
import Validator.Lower.FragmentV1.Simulation.Frames.PrivateStore

/-!
[inferred] A spill frame differs from an evaluation frame only at active
register homes. The relation below keeps all source data, suspended controls
and ABI state while accepting those newly filled, initialized home slots.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve the complete caller relation across spill-all.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem dataRel_spillFrame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (homes : ∀ layout ∈ image.allocation.frames, ∀ home ∈ layout.homes,
      home.register = none ∨ layout.function ≠ ir.frame.function → SlotSame s t (homeAddress a layout home))
    (descriptors : ∀ layout ∈ image.allocation.frames, ∀ home ∈ layout.descriptors,
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + home.baseOffset)) ∧
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + home.lengthOffset)))
    (links : ∀ layout ∈ image.allocation.frames,
      SlotSame s t (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)))
    (homeInitialized : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame),
      ∀ layout ∈ image.allocation.frames, layout.function = frame.function →
      ∀ home ∈ layout.homes, SlotInitialized t (homeAddress a layout home))
    (entry : t.entry = s.entry)
    (publicBytes : ∀ region ∈ entryRegions p a, region.role ≠ .frames → ∀ addr, region.Contains addr →
      t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr)
    (host : ∀ j, j < 10 → SlotSame s t (a.frames + BitVec.ofNat 64 (8*j)))
    (registers : ∀ layout ∈ image.allocation.frames, ∀ home ∈ layout.homes, ∀ r,
      home.register = some r → t.machine.x r = s.machine.x r)
    (base : t.machine.x 6 = s.machine.x 6) (stack : t.machine.sp = s.machine.sp)
    (reserved : t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r) :
    DataRel p image a ir t := by
  refine ⟨s.machine.pc, {
    entryContract := by simpa only [withPC, entry] using related.entryContract
    rawEntry := by simpa only [withPC, entry] using related.rawEntry
    artifactEntry := by simpa only [withPC, entry] using related.artifactEntry
    placed := placed_of_public_agreement p image a ir s t related
      (fun region member role addr inside => (publicBytes region member role addr inside).1)
    extent := related.extent
    snapshot := by simpa only [withPC, entry] using related.snapshot
    publicMemory := fun region member role addr inside =>
      ((publicBytes region member role addr inside).1).trans (related.publicMemory region member role addr inside)
    publicInitialized := fun region member role addr inside =>
      ((publicBytes region member role addr inside).2).trans (related.publicInitialized region member role addr inside)
    current := ?_
    callers := ?_
    control := by simpa only [withPC] using related.control
    completeControl := by simpa only [ControlContext.Current, withPC] using related.completeControl
    suspendedControl := suspended_slots p image a s t links _ _ related.suspendedControl
    frameShape := related.frameShape
    cellShape := related.cellShape
    homeStorage := ?_
    activeDistinct := related.activeDistinct
    savedLinks := ?_
    savedHost := ?_
    reserved := ?_
    constants := related.constants
    frameBase := base.trans related.frameBase
    stack := (stack.trans related.stack).trans (congrArg (fun snapshot => snapshot.machine.sp) entry.symm) }⟩
  · obtain ⟨layout, member, function, bindings, descriptor⟩ := related.current
    refine ⟨layout, member, function, ?_, descriptorRel_slots a ir.frame layout s _ (descriptors layout member) descriptor⟩
    apply bindingRel_spillFrame p candidate image static a ir s _ ir.frame layout member true ?_
      (fun ancestor member home hm none => homes ancestor member home hm (Or.inl none))
      (registers layout member) bindings
    intro home hm allowed
    rcases allowed with none | impossible
    · exact homes layout member home hm (Or.inl none)
    · cases impossible
  · intro caller member
    obtain ⟨layout, lm, function, bindings, descriptor⟩ := related.callers caller member
    have different : layout.function ≠ ir.frame.function := by
      rw [function]
      exact Ne.symm ((List.pairwise_cons.mp related.activeDistinct).1 caller.frame.function
        (List.mem_map.mpr ⟨caller, member, rfl⟩))
    exact ⟨layout, lm, function, bindingRel_spillFrame p candidate image static a ir s _ caller.frame layout lm false
      (fun home hm _ => homes layout lm home hm (Or.inr different))
      (fun ancestor member home hm none => homes ancestor member home hm (Or.inl none))
      (registers layout lm) bindings, descriptorRel_slots a caller.frame layout s _ (descriptors layout lm) descriptor⟩
  · intro frame active layout member function home hm
    refine ⟨homeInitialized frame active layout member function home hm, ?_⟩
    intro direct none
    have same := homes layout member home hm (Or.inl none)
    have original := related.homeStorage frame active layout member function home hm
    have read := slotSame_read s t _ same home.ty (home_scalar p candidate image static layout member home hm)
    exact same.1.trans ((original.2 direct none).trans (congrArg valueBits read.symm))
  · rw [savedLinks_withPC]
    exact savedLinks_slots p image a s t entry links _ _ related.savedLinks
  · intro j hj
    obtain ⟨initialized, value⟩ := related.savedHost j hj
    have same := host j hj
    exact ⟨slotSame_initialized s t _ same initialized,
      same.1.trans (by simpa only [withPC, entry] using value)⟩
  · exact ⟨(reserved.1.trans related.reserved.1).trans (congrArg (fun snapshot => snapshot.machine.x 18) entry.symm),
      (reserved.2.1.trans related.reserved.2.1).trans (congrArg (fun snapshot => snapshot.machine.x 29) entry.symm),
      fun r low high => ((reserved.2.2 r low high).trans (related.reserved.2.2 r low high)).trans
        (congrArg (fun snapshot => snapshot.machine.v r) entry.symm)⟩

#print axioms dataRel_spillFrame
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
