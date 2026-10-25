import Validator.Lower.FragmentV1.Simulation.Frames.Pop

/-!
[inferred] Loads of links, scratch pointers and saved registers change control
without changing the source data relation when allocated registers retain
their values. DataRel deliberately forgets only the current PC.
-- @ref LLP 0002.003#34-producers — retain the full frame invariant between encoded return and caller reload.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem dataRel_of_stateRel (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s) : DataRel p image a ir s := by
  refine ⟨s.machine.pc, ?_⟩
  simpa only [withPC] using related

theorem bindingRel_readOnly (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (frame : Frame) (layout : FunctionFrame) (active : Bool)
    (memory : t.machine.mem = s.machine.mem) (initialized : t.initialized = s.initialized)
    (registers : ∀ home ∈ layout.homes, ∀ r, home.register = some r → t.machine.x r = s.machine.x r)
    (related : BindingRel image a ir s frame layout active) : BindingRel image a ir t frame layout active := by
  intro binding member
  obtain ⟨home, hm, name, ty, aliases, values⟩ := related binding member
  refine ⟨home, hm, name, ty, ?_, ?_⟩
  · simpa only [memory, initialized, SlotInitialized] using aliases
  · intro value hv
    obtain ⟨typed, stored⟩ := values value hv
    refine ⟨typed, ?_⟩
    cases register : home.register with
    | none => simpa only [register, Option.isSome_none, Bool.and_false, Bool.false_and,
        Bool.false_eq_true, ite_false, memory, initialized, SlotInitialized] using stored
    | some r =>
      have same := registers home hm r register
      simpa only [register, Option.getD_some, same, memory, initialized, SlotInitialized] using stored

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
  · simpa only [withPC, memory] using related.placed
  · simpa only [withPC, entry] using related.snapshot
  · simpa only [withPC, memory] using related.publicMemory
  · simpa only [withPC, initialized] using related.publicInitialized
  · obtain ⟨layout, hl, function, binding, descriptor⟩ := related.current
    refine ⟨layout, hl, function, ?_, ?_⟩
    · exact bindingRel_readOnly image a ir s (withPC t s.machine.pc) ir.frame layout true
        memory initialized (registers layout hl) binding
    · simpa only [DescriptorRel, withPC, memory, initialized, SlotInitialized] using descriptor
  · intro caller member
    obtain ⟨layout, hl, function, binding, descriptor⟩ := related.callers caller member
    refine ⟨layout, hl, function, ?_, ?_⟩
    · exact bindingRel_memory_congr image a ir ir s (withPC t s.machine.pc) caller.frame layout
        rfl memory initialized rfl binding
    · simpa only [DescriptorRel, withPC, memory, initialized, SlotInitialized] using descriptor
  · simpa only [withPC] using related.control
  · simpa only [ControlContext.Current, withPC] using related.completeControl
  · simpa only [withPC, memory, initialized] using related.suspendedControl
  · simpa only [HomeStorage, withPC, memory, initialized, SlotInitialized] using related.homeStorage
  · exact (savedLinks_memory_congr p image a s (withPC t s.machine.pc) _ _ memory initialized entry).mpr related.savedLinks
  · simpa only [withPC, memory, initialized, entry, SlotInitialized] using related.savedHost
  · exact ⟨(reserved.1.trans related.reserved.1).trans (congrArg (fun x => x.machine.x 18) entry.symm),
      (reserved.2.1.trans related.reserved.2.1).trans (congrArg (fun x => x.machine.x 29) entry.symm),
      fun r lo hi => ((reserved.2.2 r lo hi).trans (related.reserved.2.2 r lo hi)).trans
        (congrArg (fun x => x.machine.v r) entry.symm)⟩
  · exact (stack.trans related.stack).trans (congrArg (fun x => x.machine.sp) entry.symm)

#print axioms dataRel_readOnly

end Validator.Lower.FragmentV1.Simulation.Frames
