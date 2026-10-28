/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallComplete.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedFrameContracts
import SClean.Split.Values.Source.ScopedCallTransfer
import S4Homes.Recipe.CallRows.CallEntry.Complete

/-!
[inferred] Strengthen actual call-entry storage paths with public scope while
retaining the configured source, allocation and complete home-relation proofs.
-- @ref LLP 0002.003#118-s4-the-route — retain scope through private call setup and callee ingress.
-/
namespace SClean.Split.Values.Source.ScopedCall
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc FragmentV1Machine
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.CallRows S4Homes.Recipe.CallRows.CallEntry
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Frames.CallEntry
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem correct (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (setup : SetupCorrect scopeFrame codeBase p image) : ScopedFrames.CallEntryCorrect scopeFrame codeBase p image := by
  intro a ir next s destinations name args site tail related todo prepared safe
  obtain ⟨syn⟩ := S4Homes.Recipe.CallRows.CallEntry.syntax_of_call p candidate image static a ir next s related destinations name args site tail todo prepared
  obtain ⟨u, t, segment, data, loads, memory, initialized, pc, current, descriptors, callers, links, suspended, spills⟩ :=
    transfer_storage scopeFrame codeBase p candidate image static smallFrame smallImage setup a ir next s related destinations name args tail prepared syn
  obtain ⟨ghostPC, before⟩ := data
  have source := S4Homes.Recipe.CallRows.CallEntry.call_source_preserved p candidate image static a ir next s related destinations name args site tail todo prepared
  obtain ⟨_, _, _, fn, lookup, counter, function, results, nextTodo, nextCallers⟩ :=
    prepareCall_preserves p {ir with todo := tail} next destinations name args prepared
  have sameFn : fn = syn.fn := Except.ok.inj (lookup.symm.trans syn.lookup)
  subst fn
  have nextFunction : next.frame.function = name := function.trans syn.fnName
  obtain ⟨node, nodeMember, nodeFunction, nodePath, nodeSource, nodeStart⟩ :=
    S4Homes.Recipe.CallRows.CallEntry.body_root p candidate image static a ir s destinations name args tail syn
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
  have preserved := S4Homes.Recipe.CallRows.CallEntry.segment_reserved p candidate image static u t loads
  have entry : t.entry = u.entry := loads.entry
  have constants := S4Homes.Recipe.CallRows.CallEntry.call_pools p candidate image static a ir next s related destinations name args tail prepared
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
    suspendedRegisters := spills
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
  · simpa only [SlotInitialized, initialized, memory, entry, withPC] using before.savedHost
  · exact ⟨(preserved.2.2.1.trans before.reserved.1).trans (congrArg (fun e => e.machine.x 18) entry.symm),
      (preserved.2.2.2.1.trans before.reserved.2.1).trans (congrArg (fun e => e.machine.x 29) entry.symm),
      fun r lo hi => ((preserved.2.2.2.2 r lo hi).trans (before.reserved.2.2 r lo hi)).trans
        (congrArg (fun e => e.machine.v r) entry.symm)⟩
  · exact (preserved.1.trans before.stack).trans (congrArg (fun e => e.machine.sp) entry.symm)

#print axioms correct
end SClean.Split.Values.Source.ScopedCall
