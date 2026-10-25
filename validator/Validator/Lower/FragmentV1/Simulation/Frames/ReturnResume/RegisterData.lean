import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.RegisterCell

/-!
[inferred] Complete invariant transport for an active register assignment.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — keep inactive caller bindings in memory while updating one active register cell.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem dataRel_setCell_register (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (cell : Nat) (ty : Ty) (addr : Addr) (value : Value)
    (owner : CellAddress image a ir cell ty addr) (current : owner.frame = ir.frame)
    (r : Fin 31) (register : owner.home.register = some r) (typed : ty.accepts value = true)
    (memory : t.machine.mem = s.machine.mem) (initialized : t.initialized = s.initialized)
    (entry : t.entry = s.entry) (written : t.machine.x r = valueBits value)
    (registers : ∀ q : Fin 31, (9 ≤ q.val ∧ q.val ≤ 15 ∨ 19 ≤ q.val ∧ q.val ≤ 28) →
      q ≠ r → t.machine.x q = s.machine.x q)
    (base : t.machine.x 6 = s.machine.x 6) (stack : t.machine.sp = s.machine.sp)
    (reserved : t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ q : Fin 32, 8 ≤ q.val → q.val < 16 → t.machine.v q = s.machine.v q) :
    DataRel p image a (withCell ir cell value) t := by
  have cellBound : cell < ir.state.nextCell := by
    simpa only [owner.sameCell] using related.cellShape.1 owner.frame owner.active owner.binding owner.bound
  refine ⟨s.machine.pc, {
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
    cellShape := cellShape_setCell p ir cell value related.cellShape cellBound
    homeStorage := ?_
    activeDistinct := related.activeDistinct
    savedLinks := ?_
    savedHost := ?_
    reserved := ?_
    constants := related.constants
    frameBase := base.trans related.frameBase
    stack := ?_ }⟩
  · simpa only [withPC, entry] using related.entryContract
  · simpa only [withPC, entry] using related.rawEntry
  · simpa only [withPC, entry] using related.artifactEntry
  · simpa only [withPC, memory] using related.placed
  · simpa only [withPC, entry] using related.snapshot
  · simpa only [withPC, withCell, memory, State.setCell] using related.publicMemory
  · simpa only [withPC, withCell, initialized, State.setCell] using related.publicInitialized
  · obtain ⟨layout, member, function, bindings, descriptors⟩ := related.current
    refine ⟨layout, member, function, ?_, ?_⟩
    · exact bindingRel_setCell_register p candidate image static a ir s (withPC t s.machine.pc) related
        cell ty addr value owner current r register typed memory initialized written registers
        ir.frame (by simp) layout member function true (by simp) bindings
    · simpa only [DescriptorRel, withPC, withCell, memory, initialized, SlotInitialized] using descriptors
  · intro caller member
    obtain ⟨layout, layoutMember, function, bindings, descriptors⟩ := related.callers caller member
    have frameNe : caller.frame ≠ ir.frame := by
      intro equal
      have names : caller.frame.function ∈ ir.callers.map (·.frame.function) := List.mem_map.mpr ⟨caller, member, rfl⟩
      exact (List.pairwise_cons.mp related.activeDistinct).1 _ names (congrArg Frame.function equal).symm
    refine ⟨layout, layoutMember, function, ?_, ?_⟩
    · exact bindingRel_setCell_register p candidate image static a ir s (withPC t s.machine.pc) related
        cell ty addr value owner current r register typed memory initialized written registers
        caller.frame (List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, member, rfl⟩))
        layout layoutMember function false (by simp [frameNe]) bindings
    · simpa only [DescriptorRel, withPC, withCell, memory, initialized, SlotInitialized] using descriptors
  · simpa only [withPC, withCell] using related.control
  · simpa only [ControlContext.Current, withPC, withCell] using related.completeControl
  · simpa only [withPC, withCell, memory, initialized] using related.suspendedControl
  · simpa only [withPC, withCell, HomeStorage, memory, initialized, SlotInitialized] using related.homeStorage
  · exact (savedLinks_memory_congr p image a s (withPC t s.machine.pc) _ _ memory initialized entry).mpr related.savedLinks
  · simpa only [withPC, memory, initialized, entry, SlotInitialized] using related.savedHost
  · exact ⟨(reserved.1.trans related.reserved.1).trans (congrArg (fun x => x.machine.x 18) entry.symm),
      (reserved.2.1.trans related.reserved.2.1).trans (congrArg (fun x => x.machine.x 29) entry.symm),
      fun q lo hi => ((reserved.2.2 q lo hi).trans (related.reserved.2.2 q lo hi)).trans
        (congrArg (fun x => x.machine.v q) entry.symm)⟩
  · exact (stack.trans related.stack).trans (congrArg (fun x => x.machine.sp) entry.symm)

#print axioms dataRel_setCell_register
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
