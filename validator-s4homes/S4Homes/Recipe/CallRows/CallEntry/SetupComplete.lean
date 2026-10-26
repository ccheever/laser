import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Preparation
import S4Homes.Recipe.CallRows.CallEntry.Syntax
import S4Homes.Recipe.CallRows.CallEntry.SpillExecution
import S4Homes.Recipe.CallRows.CallEntry.SpillRecipe

/-!
[inferred] The actual pending recipeCall supplies the allocation, complete argument
list and fresh frame. The resulting segment stops immediately before BL;
all parameter storage and the original caller's spill values are retained.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — discharge setup from the frozen recipeCall-entry premises.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Simulation.Frames
open Simulation.Frames.CallEntry (SourcePrepared PreparedBindings PreparedDescriptors parameterNames)
set_option backward.isDefEq.respectTransparency false

theorem spill_window_execution (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (ctx : Context) (context : ContextAt p image ir ctx) (start finish : Nat)
    (window : Window whole (spill ctx.frame false) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      (∀ home ∈ ctx.frame.homes, ∀ r, home.register = some r →
        t.machine.mem.readLE (homeAddress a ctx.frame home) 8 = s.machine.x r ∧ SlotInitialized t (homeAddress a ctx.frame home)) ∧
      (∀ other ∈ image.allocation.frames, other ≠ ctx.frame → ∀ offset ∈ other.slots,
        SlotSame s t (a.frames + BitVec.ofNat 64 (other.offset + offset))) := by
  have slice := (window_resolved p candidate image static whole labels all bytes gathered pools resolved
    _ start finish window)
  obtain ⟨endByte, align, _, instructions⟩ := ActionSliceAt.code image labels all _ start finish
    (registerCode ctx.frame false ctx.frame.homes) (registerCode_recipe ctx.frame false) slice
  have located := Simulation.Expressions.located_slice image a s start _ (registerCode_linear _ _ _) instructions align
    related.snapshot.1 pc
  obtain ⟨t, same, segment, data, spilled, others⟩ := encoded_spill_data p candidate image static a ir s
    (R3.dataRel_of_stateRel related) ctx.frame context.2.2.2.2.2.1 context.2.2.2.2.2.2.1 located
  refine ⟨t, segment, data, ?_, spilled, others⟩
  rw [same, Word.execute_machine, linear_pc _ _ (registerCode_linear _ _ _), pc, endByte,
    BitVec.ofNat_add, BitVec.add_assoc]

theorem setup_before_bl (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (expressions : ExpressionCorrect p image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (destinations : List Name) (name : Name) (args : List CallArg) (tail : List Task)
    (preparedCall : prepareCall p {ir with todo := tail} destinations name args = .ok next)
    (syn : Syntax p image a ir s destinations name args tail) :
    ∃ frame state prepared spilled t,
      allocateFrame syn.fn ir.state = .ok (frame, state) ∧
      prepareArgs ir.frame {callee := frame, state} syn.fn.params args = .ok prepared ∧
      next = ⟨prepared.state,
        {prepared.callee with buffers := prepared.callee.buffers ++ ir.frame.buffers.filter (·.role == .constant)},
        [.stmt syn.fn.body], ⟨ir.frame, tail, destinations⟩ :: ir.callers⟩ ∧
      Word.Segment image s spilled ∧ Word.Segment image spilled t ∧ DataRel p image a ir t ∧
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
    spill_window_execution p candidate image static a ir s related syn.whole syn.labels syn.all syn.bytes
      syn.gathered syn.pools syn.resolved syn.ctx syn.context syn.start syn.spillEnd
      syn.spillWindow syn.pc
  have invariant := sourcePrepared_allocate p candidate image static a ir s related syn.fn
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
  have callerNames := frame_binding_names static ir related.frameShape.1
  obtain ⟨fn, _, _, _, callerCells, _⟩ := related.frameShape.1
  have callerBound := related.cellShape.1 ir.frame (by simp)
  obtain ⟨t, segment, data, pc, source, bindings, descriptors, live⟩ :=
    arguments_prepared p candidate image static expressions a ir spilled syn.ctx syn.context spillData syn.whole
      syn.labels syn.all syn.bytes syn.gathered syn.pools syn.resolved syn.fn
      selfLookup syn.callee syn.calleeMember
      (syn.calleeFunction.trans syn.fnName.symm) fresh {callee := frame, state} prepared syn.fn.params args
      (fun _ hm => hm) arguments invariant initialBindings initialDescriptors syn.spillEnd syn.argumentsEnd
      syn.argumentWindow spillPC callerNames callerCells callerBound
  exact ⟨frame, state, prepared, spilled, t, allocated, arguments, nextEq, spillSegment, segment, data, pc,
    source, bindings, descriptors, spilledValues, live⟩

#print axioms spill_window_execution
#print axioms setup_before_bl
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
