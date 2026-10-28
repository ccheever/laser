/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallSetupComplete.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedCallSpill
import SClean.Split.Values.Source.ScopedCallPreparation
import S4Homes.Recipe.CallRows.CallEntry.SetupComplete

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

theorem spill_window_execution (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : S4Homes.StateRel p image a ir s)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (ctx : S4Homes.Context) (context : S4Homes.Recipe.CallRows.ContextAt p image ir ctx) (start finish : Nat)
    (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (S4Homes.spill ctx.frame false) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      (∀ home ∈ ctx.frame.homes, ∀ r, home.register = some r →
        t.machine.mem.readLE (homeAddress a ctx.frame home) 8 = s.machine.x r ∧ SlotInitialized t (homeAddress a ctx.frame home)) ∧
      (∀ other ∈ image.allocation.frames, other ≠ ctx.frame → ∀ offset ∈ other.slots,
        SlotSame s t (a.frames + BitVec.ofNat 64 (other.offset + offset))) := by
  have slice := (S4Homes.Recipe.CallRows.CallEntry.window_resolved p candidate image static whole labels all bytes gathered pools resolved
    _ start finish window)
  obtain ⟨endByte,align,within,instructions⟩ := S4Homes.Recipe.CallRows.CallEntry.ActionSliceAt.code image labels all _ start finish
    (registerCode ctx.frame false ctx.frame.homes) (S4Homes.Recipe.CallRows.CallEntry.registerCode_recipe ctx.frame false) slice
  have located := Simulation.Expressions.located_slice image a s start _ (registerCode_linear _ _ _) instructions align
    related.snapshot.1 pc
  have smallCode : 4*(registerCode ctx.frame false ctx.frame.homes).length < 2^64 := by
    have count := static.placement.2.1
    omega
  obtain ⟨t,same,segment,data,spilled,others⟩ := encoded_spill_data scopeFrame codeBase p candidate image static smallFrame smallImage a ir s
    (R3.dataRel_of_stateRel related) ctx.frame context.2.2.2.2.2.1 context.2.2.2.2.2.2.1 smallCode located
  refine ⟨t, segment, data, ?_, spilled, others⟩
  rw [same, Word.execute_machine, linear_pc _ _ (registerCode_linear _ _ _), pc, endByte,
    BitVec.ofNat_add, BitVec.add_assoc]

theorem setup_before_bl (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (expressions : ScopedExpressions.Correct scopeFrame codeBase p image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (related : S4Homes.StateRel p image a ir s)
    (destinations : List Name) (name : Name) (args : List CallArg) (tail : List Task)
    (preparedCall : prepareCall p {ir with todo := tail} destinations name args = .ok next)
    (syn : S4Homes.Recipe.CallRows.CallEntry.Syntax p image a ir s destinations name args tail) :
    ∃ frame state prepared spilled t,
      allocateFrame syn.fn ir.state = .ok (frame, state) ∧
      prepareArgs ir.frame {callee := frame, state} syn.fn.params args = .ok prepared ∧
      next = ⟨prepared.state,
        {prepared.callee with buffers := prepared.callee.buffers ++ ir.frame.buffers.filter (·.role == .constant)},
        [.stmt syn.fn.body], ⟨ir.frame, tail, destinations⟩ :: ir.callers⟩ ∧
      PublicSegments.Segment image scopeFrame codeBase s spilled ∧ PublicSegments.Segment image scopeFrame codeBase spilled t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 syn.argumentsEnd ∧
      SourcePrepared syn.fn ir.state.nextCell ir.frame ir.state prepared ∧
      PreparedBindings image a ir syn.callee prepared t ∧ PreparedDescriptors a syn.callee prepared t ∧
      (∀ home ∈ syn.ctx.frame.homes, ∀ r, home.register = some r →
        spilled.machine.mem.readLE (homeAddress a syn.ctx.frame home) 8 = s.machine.x r ∧ SlotInitialized spilled (homeAddress a syn.ctx.frame home)) ∧
      LiveSlotsSame image a ir spilled t := by
  obtain ⟨fn, frame, state, prepared, lookup, allocated, arguments, nextEq⟩ :=
    prepareCall_effect p {ir with todo := tail} next destinations name args preparedCall
  have sameFn : fn = syn.fn := Except.ok.inj (lookup.symm.trans syn.lookup)
  subst fn
  have selfLookup : p.function syn.fn.name = .ok syn.fn := by rw [syn.fnName]; exact syn.lookup
  obtain ⟨spilled, spillSegment, spillData, spillPC, spilledValues, _⟩ :=
    spill_window_execution scopeFrame codeBase p candidate image static smallFrame smallImage a ir s related syn.whole syn.labels syn.all syn.bytes
      syn.gathered syn.pools syn.resolved syn.ctx syn.context syn.start syn.spillEnd
      syn.spillWindow syn.pc
  have invariant := S4Homes.Recipe.CallRows.CallEntry.sourcePrepared_allocate p candidate image static a ir s related syn.fn
    selfLookup frame state allocated
  have initialBindings : PreparedBindings image a ir syn.callee {callee := frame, state} spilled := by
    intro binding member supplied
    cases supplied
  have initialDescriptors : PreparedDescriptors a syn.callee {callee := frame, state} spilled := by
    have empty := (allocateFrame_effect syn.fn ir.state frame state allocated).2.2.1
    intro buffer member
    simp only [empty, List.not_mem_nil] at member
  have fresh : ∀ old ∈ ir.frame :: ir.callers.map (·.frame), syn.callee.function ≠ old.function := by
    have fresh := prepareCall_nonrecursive p {ir with todo := tail} next destinations name args preparedCall
    intro old active
    rw [syn.calleeFunction]
    rcases List.mem_cons.mp active with rfl | older
    · exact fresh.1
    · obtain ⟨caller, member, same⟩ := List.mem_map.mp older
      simpa only [← same] using fresh.2 caller member
  have callerNames := S4Homes.Recipe.CallRows.CallEntry.frame_binding_names static ir related.frameShape.1
  obtain ⟨fn, _, _, _, callerCells, _⟩ := related.frameShape.1
  have callerBound := related.cellShape.1 ir.frame (by simp)
  obtain ⟨t, segment, data, pc, source, bindings, descriptors, live⟩ :=
    arguments_prepared scopeFrame codeBase p candidate image static smallFrame smallImage expressions a ir spilled syn.ctx syn.context spillData syn.whole
      syn.labels syn.all syn.bytes syn.gathered syn.pools syn.resolved syn.fn
      selfLookup syn.callee syn.calleeMember
      (syn.calleeFunction.trans syn.fnName.symm) fresh {callee := frame, state} prepared syn.fn.params args
      (fun _ hm => hm) arguments invariant initialBindings initialDescriptors syn.spillEnd syn.argumentsEnd
      syn.argumentWindow spillPC callerNames callerCells callerBound
  exact ⟨frame, state, prepared, spilled, t, allocated, arguments, nextEq, spillSegment, segment, data, pc,
    source, bindings, descriptors, spilledValues, live⟩

#print axioms setup_before_bl
end SClean.Split.Values.Source.ScopedCall
