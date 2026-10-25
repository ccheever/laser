import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.TransferStorage
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.ConstantInheritance
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.RootNode
import Validator.Lower.FragmentV1.Simulation.Frames.Split

/-!
[inferred] Assemble the complete call-entry relation from the actual source
preparation and certified machine prefix. No callee summary or other frame
row is used; the source transition's safety is stronger than setup requires.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — establish full frame and structural-control transfer at callee body entry.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem segment_reserved (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (s t : FragmentV1Machine.State) (segment : Word.Segment image s t) :
    t.machine.sp = s.machine.sp ∧ t.machine.x 6 = s.machine.x 6 ∧
      t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r := by
  obtain ⟨instructions, rfl, located, safe⟩ := segment
  exact Word.reserved_execute instructions s (fun instruction hm =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 instruction (Word.located_member image instructions s located instruction hm))

theorem correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) : CallEntryCorrect p image := by
  intro a ir next s destinations name args site tail related todo prepared safe
  obtain ⟨syn⟩ := syntax_of_call p candidate image static a ir next s related destinations name args site tail todo prepared
  obtain ⟨u, t, segment, data, loads, memory, initialized, pc, current, storage, descriptors, callers, links, suspended⟩ :=
    transfer_storage p candidate image static a ir next s related destinations name args tail prepared syn
  obtain ⟨ghostPC, before⟩ := data
  have source := call_source_preserved p candidate image static a ir next s related destinations name args site tail todo prepared
  obtain ⟨_, _, _, fn, lookup, counter, function, results, nextTodo, nextCallers⟩ :=
    prepareCall_preserves p {ir with todo := tail} next destinations name args prepared
  have sameFn : fn = syn.fn := Except.ok.inj (lookup.symm.trans syn.lookup)
  subst fn
  have nextFunction : next.frame.function = name := function.trans syn.fnName
  obtain ⟨node, nodeMember, nodeFunction, nodePath, nodeSource, nodeStart⟩ :=
    body_root p candidate image static a ir s destinations name args tail syn
  have control : ControlContext.Current p image a next t := by
    refine ⟨syn.fn, ?_, ⟨[], .statement syn.fn.body, []⟩, ?_, node, nodeMember,
      nodeFunction.trans nextFunction.symm, nodePath, nodeSource, ?_, ?_⟩
    · rw [nextFunction]; exact syn.lookup
    · apply List.mem_append_left
      rw [ControlContext.statement.eq_def]
      exact List.mem_cons_self
    · simp only [ControlContext.Node.matches, nextTodo, List.map_cons, ControlContext.point, List.map_nil]
    · rw [nodeStart]; exact pc
  have weakControl : ∃ node ∈ image.nodes, node.function = next.frame.function ∧ node.source.matches next.todo ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 node.code.startByte := by
    exact ⟨node, nodeMember, nodeFunction.trans nextFunction.symm, by rw [nodeSource, nextTodo]; rfl,
      by rw [nodeStart]; exact pc⟩
  have preserved := segment_reserved p candidate image static u t loads
  have entry : t.entry = u.entry := loads.entry
  have constants := call_pools p candidate image static a ir next s related destinations name args tail prepared
  refine ⟨t, segment, {
    entryContract := ?_
    rawEntry := ?_
    artifactEntry := ?_
    placed := ?_
    extent := before.extent
    snapshot := ?_
    publicMemory := ?_
    publicInitialized := ?_
    current := ⟨syn.callee, syn.calleeMember, syn.calleeFunction.trans nextFunction.symm, current, descriptors⟩
    callers := callers
    control := weakControl
    completeControl := control
    suspendedControl := suspended
    frameShape := source.frameShape
    cellShape := source.cellShape
    homeStorage := ?_
    activeDistinct := source.activeDistinct
    savedLinks := links
    savedHost := ?_
    reserved := ?_
    constants := constants
    frameBase := preserved.2.1.trans before.frameBase
    stack := ?_ }⟩
  · simpa only [entry, withPC] using before.entryContract
  · simpa only [entry, withPC] using before.rawEntry
  · simpa only [entry, withPC] using before.artifactEntry
  · simpa only [memory, withPC] using before.placed
  · simpa only [entry, withPC] using before.snapshot
  · intro region rm role addr inside
    rw [memory, source.memory]
    exact before.publicMemory region rm role addr inside
  · intro region rm role addr inside
    rw [initialized, source.initialized]
    exact before.publicInitialized region rm role addr inside
  · intro frame active layout lm layoutFunction
    rcases List.mem_cons.mp active with same | older
    · subst frame
      have sameLayout := layout_unique p candidate image static layout syn.callee lm syn.calleeMember
        (layoutFunction.trans (nextFunction.trans syn.calleeFunction.symm))
      subst layout
      exact storage
    · have activeOld : frame ∈ ir.frame :: ir.callers.map (·.frame) := by
        rw [nextCallers] at older
        simpa only [List.map_cons] using older
      have oldStorage := before.homeStorage frame activeOld layout lm layoutFunction
      simpa only [HomeStorage, memory, initialized, SlotInitialized, withPC] using oldStorage
  · simpa only [SlotInitialized, initialized, memory, entry, withPC] using before.savedHost
  · exact ⟨(preserved.2.2.1.trans before.reserved.1).trans (congrArg (fun e => e.machine.x 18) entry.symm),
      (preserved.2.2.2.1.trans before.reserved.2.1).trans (congrArg (fun e => e.machine.x 29) entry.symm),
      fun r lo hi => ((preserved.2.2.2.2 r lo hi).trans (before.reserved.2.2 r lo hi)).trans
        (congrArg (fun e => e.machine.v r) entry.symm)⟩
  · exact (preserved.1.trans before.stack).trans (congrArg (fun e => e.machine.sp) entry.symm)

#print axioms correct
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
