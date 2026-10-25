import S4Homes.R3.Contracts

/-!
[observed] S3's read-only frame transport, with exactly the removed
homeStorage field omitted. Binding, saved-link and memory-congruence lemmas
are reused without change. This supports loads and PC/scratch changes.
-- @ref LLP 0002.003#118-s4-the-route — retain complete S4 data without backing undefined homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem dataRel_readOnly (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (memory : t.machine.mem = s.machine.mem) (initialized : t.initialized = s.initialized)
    (entry : t.entry = s.entry)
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
    placed := ?_
    extent := related.extent
    snapshot := ?_
    publicMemory := ?_
    publicInitialized := ?_
    current := ?_
    callers := ?_
    control := ?_
    completeControl := ?_
    suspendedControl := ?_
    suspendedRegisters := by
      simpa only [withPC, initialized, SlotInitialized] using related.suspendedRegisters
    frameShape := related.frameShape
    cellShape := related.cellShape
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
  · simpa only [withPC, memory] using related.placed
  · simpa only [withPC, entry] using related.snapshot
  · simpa only [withPC, memory] using related.publicMemory
  · simpa only [withPC, initialized] using related.publicInitialized
  · obtain ⟨layout, hl, function, binding, descriptor⟩ := related.current
    refine ⟨layout, hl, function, ?_, ?_⟩
    · exact Simulation.Frames.bindingRel_readOnly image a ir s (withPC t s.machine.pc) ir.frame layout true
        memory initialized (registers layout hl) binding
    · simpa only [DescriptorRel, withPC, memory, initialized, SlotInitialized] using descriptor
  · intro caller member
    obtain ⟨layout, hl, function, binding, descriptor⟩ := related.callers caller member
    refine ⟨layout, hl, function, ?_, ?_⟩
    · exact Simulation.Frames.bindingRel_memory_congr image a ir ir s (withPC t s.machine.pc) caller.frame layout
        rfl memory initialized rfl binding
    · simpa only [DescriptorRel, withPC, memory, initialized, SlotInitialized] using descriptor
  · simpa only [withPC] using related.control
  · simpa only [ControlContext.Current, withPC] using related.completeControl
  · simpa only [withPC, memory, initialized] using related.suspendedControl
  · exact (Simulation.Frames.savedLinks_memory_congr p image a s (withPC t s.machine.pc) _ _ memory initialized entry).mpr related.savedLinks
  · simpa only [withPC, memory, initialized, entry, SlotInitialized] using related.savedHost
  · exact ⟨(reserved.1.trans related.reserved.1).trans (congrArg (fun x => x.machine.x 18) entry.symm),
      (reserved.2.1.trans related.reserved.2.1).trans (congrArg (fun x => x.machine.x 29) entry.symm),
      fun r lo hi => ((reserved.2.2 r lo hi).trans (related.reserved.2.2 r lo hi)).trans
        (congrArg (fun x => x.machine.v r) entry.symm)⟩
  · exact (stack.trans related.stack).trans (congrArg (fun x => x.machine.sp) entry.symm)


theorem stateRel_accesses {p : Program} {image : Image} {a : EntryInput}
    {ir : Config} {s : FragmentV1Machine.State} (h : StateRel p image a ir s)
    (accesses : List Showcase.FragmentV1.Access) :
    StateRel p image a {ir with state := {ir.state with accesses}} s := by
  exact { h with }

theorem dataRel_accesses {p : Program} {image : Image} {a : EntryInput}
    {ir : Config} {s : FragmentV1Machine.State} (h : DataRel p image a ir s)
    (accesses : List Showcase.FragmentV1.Access) :
    DataRel p image a {ir with state := {ir.state with accesses}} s := by
  obtain ⟨pc, h⟩ := h
  exact ⟨pc, stateRel_accesses h accesses⟩

#print axioms dataRel_readOnly
#print axioms stateRel_accesses
end Validator.Lower.FragmentV1.S4Homes.R3
