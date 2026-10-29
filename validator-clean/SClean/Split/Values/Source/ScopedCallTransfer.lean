/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallTransfer.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedCallSetupContract
import SClean.Split.Values.Source.ScopedCallBranch
import SClean.Split.Values.Source.ScopedCallIngress
import SClean.Split.Values.Source.ScopedCallParameterLoop
import S4Homes.Recipe.CallRows.CallEntry.Transfer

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

theorem transfer_storage (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (setup : SetupCorrect scopeFrame codeBase p image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (related : S4Homes.StateRel p image a ir s)
    (destinations : List Name) (name : Name) (args : List CallArg) (tail : List Task)
    (preparedCall : prepareCall p {ir with todo := tail} destinations name args = .ok next)
    (syn : S4Homes.Recipe.CallRows.CallEntry.Syntax p image a ir s destinations name args tail) :
    ∃ u t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir u ∧ Word.Segment image u t ∧
      t.machine.mem = u.machine.mem ∧ t.initialized = u.initialized ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 syn.bodyStart ∧
      BindingRel image a next t next.frame syn.callee true ∧
      DescriptorRel a next.frame syn.callee t ∧
      (∀ caller ∈ next.callers, ∃ layout ∈ image.allocation.frames,
        layout.function = caller.frame.function ∧ BindingRel image a next t caller.frame layout false ∧
          DescriptorRel a caller.frame layout t) ∧
      SavedLinkRel p image a t (next.frame :: next.callers.map (·.frame)) next.callers ∧
      ControlContext.Suspended p image a t.machine.mem t.initialized next.frame.function next.callers ∧
      (∀ caller ∈ next.callers, ∀ layout ∈ image.allocation.frames, layout.function = caller.frame.function →
        ∀ home ∈ layout.homes, home.register.isSome = true → SlotInitialized t (homeAddress a layout home)) := by
  obtain ⟨frame, state, prepared, spilled, beforeBL, allocated, S4Homes.Recipe.CallRows.CallEntry.arguments, nextEq,
    spillSegment, argumentSegment, beforeData, beforePC, source, bindings, descriptors, spilledValues, argumentLive⟩ :=
    setup a ir next s related destinations name args tail preparedCall syn
  obtain ⟨atLabel, branchSegment, labelData, labelPC, link, bindings, descriptors, branchLive⟩ :=
    branch_to_callee scopeFrame codeBase p candidate image static smallFrame smallImage a ir s beforeBL beforeData destinations name args tail syn prepared
      bindings descriptors beforePC
  have selfLookup : p.function syn.fn.name = .ok syn.fn := by rw [syn.fnName]; exact syn.lookup
  have fresh : ∀ old ∈ ir.frame :: ir.callers.map (·.frame), syn.callee.function ≠ old.function := by
    have fresh := prepareCall_nonrecursive p {ir with todo := tail} next destinations name args preparedCall
    intro old active
    rw [syn.calleeFunction]
    rcases List.mem_cons.mp active with rfl | older
    · exact fresh.1
    · obtain ⟨caller, member, same⟩ := List.mem_map.mp older
      simpa only [← same] using fresh.2 caller member
  have supplied : ∀ name, name ∈ prepared.supplied ↔ name ∈ syn.fn.params.flatMap parameterNames := by
    intro name
    simpa only [List.not_mem_nil, or_false] using
      prepareArgs_supplied ir.frame {callee := frame, state} prepared syn.fn.params args S4Homes.Recipe.CallRows.CallEntry.arguments name
  obtain ⟨u, loadStart, prefixSegment, uData, uPC, loadWindow, ready, descriptors, saved, linkInit, prefixLive⟩ :=
    prologue_prefix scopeFrame codeBase p candidate image static smallFrame smallImage a ir atLabel labelData syn.whole syn.labels syn.all syn.bytes syn.gathered
      syn.pools syn.resolved syn.fn syn.callee syn.calleeMember fresh prepared bindings descriptors
      syn.calleeStart syn.bodyStart syn.prologueWindow labelPC
  have calleeFn := syn.calleeFunction.trans syn.fnName.symm
  have nextState : next.state = prepared.state := by rw [nextEq]
  have nextBindings : next.frame.bindings = prepared.callee.bindings := by rw [nextEq]
  have nextCallers : next.callers = ⟨ir.frame, tail, destinations⟩ :: ir.callers := by rw [nextEq]
  have inactive := S4Homes.Recipe.CallRows.CallEntry.prepared_binding_memory p candidate image static a ir next u uData syn.fn selfLookup syn.callee syn.calleeMember calleeFn prepared source
    ready supplied nextState nextBindings tail destinations nextCallers
  have checked := (static.allocation.2.2.1 syn.callee syn.calleeMember).2.2.2.2.2.2.2.1 syn.fn
    (lookup_function selfLookup).1 calleeFn.symm
  have bindingNames : prepared.callee.bindings.map (·.decl.name) = syn.fn.locals.map (·.name) := by
    rw [← source.declarations, List.map_map]; rfl
  have homeNames : (syn.callee.homes.map (·.name)).Nodup := by rw [checked.1, ← bindingNames]; exact source.names
  obtain ⟨ghostPC, uRelated⟩ := uData
  have parameterHomes := S4Homes.Recipe.CallRows.CallEntry.prepared_parameter_homes p candidate image static a ir u syn.fn selfLookup syn.callee
    syn.calleeMember calleeFn prepared source ready supplied
  obtain ⟨t, loadSegment, tPC, memory, initialized, base, registers⟩ :=
    load_parameters scopeFrame codeBase p candidate image static smallFrame smallImage a u syn.whole syn.labels syn.all syn.bytes syn.gathered syn.pools syn.resolved
      syn.callee syn.calleeMember syn.fn.params homeNames parameterHomes uRelated.snapshot.1 uRelated.frameBase
      (by rw [show u.entry.regions = entryRegions p a from uRelated.snapshot.2]; exact privateFrameRegion_mem p a)
      uRelated.artifactEntry.frameNoWrap loadStart syn.bodyStart loadWindow uPC
  have active := S4Homes.Recipe.CallRows.CallEntry.activate_callee p candidate image static a ir next u t syn.fn selfLookup syn.callee syn.calleeMember
    calleeFn prepared source nextState nextBindings supplied inactive memory initialized
    (fun home hm r hr hp => by simpa only [hp, ite_true] using registers home hm r hr)
  have calleeDescriptors : DescriptorRel a next.frame syn.callee t := by
    have before := S4Homes.Recipe.CallRows.CallEntry.inherited_descriptorRel p candidate image static a ir next u syn.fn selfLookup syn.callee
      syn.calleeMember calleeFn frame state prepared args S4Homes.Recipe.CallRows.CallEntry.arguments descriptors (by rw [nextEq])
      (prepareCall_noPoolCollision p {ir with todo := tail} next destinations name args syn.fn frame state prepared
        preparedCall syn.lookup allocated S4Homes.Recipe.CallRows.CallEntry.arguments)
    simpa only [DescriptorRel, memory, initialized, SlotInitialized] using before
  have live := liveSlotsSame_trans image a ir spilled atLabel u
    (liveSlotsSame_trans image a ir spilled beforeBL atLabel argumentLive branchLive) prefixLive
  have uSpilled (layout : FunctionFrame) (lm : layout ∈ image.allocation.frames)
      (function : layout.function = ir.frame.function) (home : Home) (hm : home ∈ layout.homes)
      (r : Fin 31) (hr : home.register = some r) :
      u.machine.mem.readLE (homeAddress a layout home) 8 = s.machine.x r ∧ SlotInitialized u (homeAddress a layout home) := by
    have same := S4Homes.Recipe.CallRows.CallEntry.layout_unique p candidate image static layout syn.ctx.frame lm syn.context.2.2.2.2.2.1
      (function.trans syn.context.2.2.2.2.2.2.1.symm)
    subst layout
    have slot := live ir.frame (by simp) syn.ctx.frame syn.context.2.2.2.2.2.1 syn.context.2.2.2.2.2.2.1
      home.offset (live_home syn.ctx.frame home hm)
    exact ⟨slot.1.trans (spilledValues home hm r hr).1,
      slotSame_initialized spilled u _ slot (spilledValues home hm r hr).2⟩
  have callersBefore := S4Homes.Recipe.CallRows.CallEntry.pushed_callers p candidate image static a {ir with todo := tail} next s u
    (relatedTodo := ir.todo) related ⟨ghostPC, uRelated⟩ destinations name args preparedCall uSpilled
  have callersAfter : ∀ caller ∈ next.callers, ∃ layout ∈ image.allocation.frames,
      layout.function = caller.frame.function ∧ BindingRel image a next t caller.frame layout false ∧
        DescriptorRel a caller.frame layout t := by
    intro caller cm
    obtain ⟨layout, lm, function, bound, descriptors⟩ := callersBefore caller cm
    exact ⟨layout, lm, function,
      bindingRel_memory_congr image a next next u t caller.frame layout rfl memory initialized rfl bound,
      by simpa only [DescriptorRel, memory, initialized, SlotInitialized] using descriptors⟩
  have preparedFn : prepared.callee.function = syn.fn.name :=
    (prepareArgs_preserves ir.frame {callee := frame, state} prepared syn.fn.params args S4Homes.Recipe.CallRows.CallEntry.arguments).2.2.2.2.1.trans
      (allocateFrame_effect syn.fn ir.state frame state allocated).1
  have nextFunction : next.frame.function = name := by rw [nextEq]; exact preparedFn.trans syn.fnName
  have savedAt : t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (syn.callee.offset + syn.callee.savedLink)) 8 =
      a.imageBase + BitVec.ofNat 64 syn.returnByte := by rw [memory]; exact saved.trans link
  have savedInit : SlotInitialized t (a.frames + BitVec.ofNat 64 (syn.callee.offset + syn.callee.savedLink)) := by
    simpa only [SlotInitialized, initialized] using linkInit
  have olderLinks : SavedLinkRel p image a t (ir.frame :: ir.callers.map (·.frame)) ir.callers := by
    exact (savedLinks_memory_congr p image a u t _ _ memory initialized (PublicSegments.erase loadSegment).entry).mpr
      (by simpa only [savedLinks_withPC] using uRelated.savedLinks)
  refine ⟨u, t, PublicSegments.trans (PublicSegments.trans (PublicSegments.trans (PublicSegments.trans spillSegment argumentSegment) branchSegment) prefixSegment) loadSegment,
    ⟨ghostPC, uRelated⟩, PublicSegments.erase loadSegment, memory, initialized, tPC, active, calleeDescriptors, callersAfter, ?_, ?_, ?_⟩
  · rw [nextCallers]
    change _ ∧ SavedLinkRel p image a t (ir.frame :: ir.callers.map (·.frame)) ir.callers
    refine ⟨⟨syn.callee, syn.calleeMember, syn.calleeFunction.trans nextFunction.symm, savedInit,
      syn.boundary, syn.boundaryMember, syn.boundaryCaller, syn.boundaryCallee.trans nextFunction.symm, ?_, ?_⟩, olderLinks⟩
    · rw [syn.boundaryContinuation]
      exact S4Homes.Recipe.CallRows.CallEntry.continuation_matches tail
    · rw [syn.boundaryReturn]; exact savedAt
  · rw [nextFunction, nextCallers]
    refine ⟨syn.ctx.fn, syn.context.2.2.2.1, syn.source, syn.sourceMember, destinations, args, syn.sourceSite,
      syn.sourceCall, rfl, syn.sourceTail.symm, ?_, ?_⟩
    · refine ⟨syn.boundary, syn.boundaryMember, syn.boundaryCaller, syn.boundaryCallee, ?_, ?_,
        syn.callee, syn.calleeMember, syn.calleeFunction, savedInit, ?_⟩
      · exact syn.boundaryPath.trans syn.sourcePath.symm
      · rw [syn.boundaryContinuation, syn.sourceTail]
      · rw [syn.boundaryReturn]; exact savedAt
    · simpa only [memory, initialized, withPC] using uRelated.suspendedControl
  · intro caller hc layout hl hf home hh reg
    rw [nextCallers] at hc
    rcases List.mem_cons.mp hc with rfl | older
    · cases register : home.register with
      | none => simp only [register, Option.isSome_none, Bool.false_eq_true] at reg
      | some r =>
        simpa only [SlotInitialized, initialized] using (uSpilled layout hl hf home hh r register).2
    · simpa only [SlotInitialized, initialized, withPC] using
        uRelated.suspendedRegisters caller older layout hl hf home hh reg

#print axioms transfer_storage
end SClean.Split.Values.Source.ScopedCall
