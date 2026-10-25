import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.SetupComplete
import Validator.Lower.FragmentV1.Simulation.Frames.Link
import Validator.Lower.FragmentV1.Simulation.Expressions.ControlPost

/-!
[inferred] Execute the certified BL while retaining all prepared storage.
Its new PC is the actual callee label and its LR is the actual return site.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — link the completed call setup to callee ingress.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

theorem prepared_readOnly (image : Image) (a : EntryInput) (ir : Config)
    (layout : FunctionFrame) (prepared : Prepared) (s t : FragmentV1Machine.State)
    (bindings : PreparedBindings image a ir layout prepared s)
    (descriptors : PreparedDescriptors a layout prepared s)
    (memory : t.machine.mem = s.machine.mem) (initialized : t.initialized = s.initialized) :
    PreparedBindings image a ir layout prepared t ∧ PreparedDescriptors a layout prepared t := by
  constructor
  · intro binding bm supplied
    exact ReadyBinding.transport image a ir layout prepared.state prepared.state s t binding
      (bindings binding bm supplied) rfl (fun _ _ _ => slotSame_readOnly s t _ memory initialized)
  · intro buffer bm
    exact ReadyDescriptor.transport a layout s t buffer (descriptors buffer bm)
      (fun _ _ _ => ⟨slotSame_readOnly s t _ memory initialized, slotSame_readOnly s t _ memory initialized⟩)

theorem branch_to_callee (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (original s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (destinations : List Name) (name : Name) (args : List CallArg) (tail : List Task)
    (syn : Syntax p image a ir original destinations name args tail)
    (prepared : Prepared) (bindings : PreparedBindings image a ir syn.callee prepared s)
    (descriptors : PreparedDescriptors a syn.callee prepared s)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 syn.argumentsEnd) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 syn.calleeStart ∧
      t.machine.x 30 = a.imageBase + BitVec.ofNat 64 syn.returnByte ∧
      PreparedBindings image a ir syn.callee prepared t ∧ PreparedDescriptors a syn.callee prepared t ∧
      LiveSlotsSame image a ir s t := by
  obtain ⟨ghostPC, related⟩ := data
  have slice := window_resolved p candidate image static syn.whole syn.labels syn.all syn.bytes
    syn.gathered syn.pools syn.resolved _ syn.argumentsEnd syn.returnByte syn.branchWindow
  obtain ⟨fresh, output, instructions, built, gathered, _, resolved, aligned, bound, located⟩ := slice
  let offset := BitVec.ofInt 64 (Int.ofNat syn.calleeStart - Int.ofNat syn.argumentsEnd)
  have located := Expressions.located_single image a s syn.argumentsEnd (.branch true offset)
    syn.branchSlice aligned related.snapshot.1 pc
  obtain ⟨t, same, segment, tData, link, endPC⟩ := encoded_bl_data p candidate image static a ir s
    ⟨ghostPC, related⟩ offset located
  have readOnly := bl_preserves_mem s offset
  have memory : t.machine.mem = s.machine.mem := by rw [same]; exact readOnly.1
  have initialized : t.initialized = s.initialized := by rw [same]; exact readOnly.2
  have ready := prepared_readOnly image a ir syn.callee prepared s t bindings descriptors memory initialized
  refine ⟨t, segment, tData, ?_, ?_, ready.1, ready.2,
    liveSlotsSame_readOnly image a ir s t memory initialized⟩
  · rw [endPC, pc]
    exact Expressions.jump_address a.imageBase syn.argumentsEnd syn.calleeStart
  · rw [link, pc, syn.returnAt, BitVec.ofNat_add, BitVec.add_assoc]
    rfl

#print axioms branch_to_callee
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
