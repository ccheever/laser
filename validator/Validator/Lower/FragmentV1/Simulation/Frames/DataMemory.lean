import Validator.Lower.FragmentV1.Simulation.Frames.MetadataMemory

/-!
[inferred] Preserve the entire source data relation from the explicit live
storage footprint. Scratch, evaluation, result, and inactive static-frame
memory may differ; public bytes, host saves and active live slots agree.
-- @ref LLP 0002.003#34-producers — frame private setup stores against every field of StateRel.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem dataRel_memoryFrame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (same : LiveSlotsSame image a ir s t) (entry : t.entry = s.entry)
    (placed : FragmentV1Machine.Placed image.words a.imageBase t.machine.mem)
    (publicBytes : ∀ region ∈ entryRegions p a, region.role ≠ .frames → ∀ addr, region.Contains addr →
      t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr)
    (host : ∀ j, j < 10 → SlotSame s t (a.frames + BitVec.ofNat 64 (8*j)))
    (registers : ∀ layout ∈ image.allocation.frames, ∀ home ∈ layout.homes, ∀ r,
      home.register = some r → t.machine.x r = s.machine.x r)
    (base : t.machine.x 6 = s.machine.x 6) (stack : t.machine.sp = s.machine.sp)
    (reserved : t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r) :
    DataRel p image a ir t := by
  refine ⟨s.machine.pc, ?_⟩
  refine {
    entryContract := ?_
    rawEntry := ?_
    artifactEntry := ?_
    placed := placed
    extent := related.extent
    snapshot := ?_
    publicMemory := ?_
    publicInitialized := ?_
    current := ?_
    callers := ?_
    control := ?_
    completeControl := ?_
    suspendedControl := ?_
    frameShape := related.frameShape
    cellShape := related.cellShape
    homeStorage := ?_
    activeDistinct := related.activeDistinct
    savedLinks := ?_
    savedHost := ?_
    reserved := ?_
    constants := related.constants
    frameBase := base.trans related.frameBase
    stack := ?_ }
  · simpa only [withPC, entry] using related.entryContract
  · simpa only [withPC, entry] using related.rawEntry
  · simpa only [withPC, entry] using related.artifactEntry
  · simpa only [withPC, entry] using related.snapshot
  · intro region hr role addr inside
    exact ((publicBytes region hr role addr inside).1).trans (related.publicMemory region hr role addr inside)
  · intro region hr role addr inside
    exact ((publicBytes region hr role addr inside).2).trans (related.publicInitialized region hr role addr inside)
  · obtain ⟨layout, hl, function, bindings, descriptors⟩ := related.current
    exact ⟨layout, hl, function,
      bindingRel_memoryFrame p candidate image static a ir s _ same ir.frame (by simp)
        layout hl function true (registers layout hl) bindings,
      descriptorRel_memoryFrame image a ir s _ same ir.frame (by simp) layout hl function descriptors⟩
  · intro caller member
    obtain ⟨layout, hl, function, bindings, descriptors⟩ := related.callers caller member
    have active : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
      List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, member, rfl⟩)
    exact ⟨layout, hl, function,
      bindingRel_memoryFrame p candidate image static a ir s _ same caller.frame active
        layout hl function false (registers layout hl) bindings,
      descriptorRel_memoryFrame image a ir s _ same caller.frame active layout hl function descriptors⟩
  · simpa only [withPC] using related.control
  · simpa only [ControlContext.Current, withPC] using related.completeControl
  · exact suspended_memoryFrame p image a ir s _ same ir.frame (by simp) ir.callers
      (fun _ member => member) related.suspendedControl
  · intro frame active layout hl function home hm
    have slot := same frame active layout hl function home.offset (live_home layout home hm)
    have original := related.homeStorage frame active layout hl function home hm
    refine ⟨slotSame_initialized s t _ slot original.1, ?_⟩
    intro direct register
    have read := slotSame_read s t _ slot home.ty (home_scalar p candidate image static layout hl home hm)
    exact slot.1.trans ((original.2 direct register).trans (congrArg valueBits read.symm))
  · rw [savedLinks_withPC]
    exact savedLinks_memoryFrame p image a ir s t same entry _ _ (fun _ member => member) related.savedLinks
  · intro j hj
    obtain ⟨initialized, value⟩ := related.savedHost j hj
    have slot := host j hj
    refine ⟨slotSame_initialized s t _ slot initialized, ?_⟩
    rw [show (withPC t s.machine.pc).entry = s.entry from entry]
    exact slot.1.trans value
  · exact ⟨(reserved.1.trans related.reserved.1).trans (congrArg (fun x => x.machine.x 18) entry.symm),
      (reserved.2.1.trans related.reserved.2.1).trans (congrArg (fun x => x.machine.x 29) entry.symm),
      fun r lo hi => ((reserved.2.2 r lo hi).trans (related.reserved.2.2 r lo hi)).trans
        (congrArg (fun x => x.machine.v r) entry.symm)⟩
  · exact (stack.trans related.stack).trans (congrArg (fun x => x.machine.sp) entry.symm)

#print axioms dataRel_memoryFrame

end Validator.Lower.FragmentV1.Simulation.Frames
