import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.ExpressionWindow
import S4Homes.Recipe.CallRows.CallEntry.Buffer

/-!
[observed] Port of S3 value-argument composition, consuming ExpressionCorrect as a
premise. The recipeExpression-window lemma supplies its exact syntactic slice.
-- @ref LLP 0002.003#118-s4-the-route — evaluate a value actual and initialize its complete callee slot.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Simulation.Frames
open Simulation.Frames.CallEntry (SourcePrepared PreparedBindings ReadyBinding DescriptorSlotsSame
  eval_cells value_ready home_descriptor_ne value_not_inout validated_parameter_names)
set_option backward.isDefEq.respectTransparency false

theorem evaluation_preserves_slot (a : EntryInput) (ctx : S4Homes.Context) (depth offset : Nat)
    (s t : FragmentV1Machine.State) (frame : EvaluationFrame a ctx depth s t)
    (separate : ∀ k, depth ≤ k → k < ctx.frame.temporaries.length →
      SlotSeparate a.frames offset (ctx.frame.offset + ctx.frame.temporaries[k]!)) :
    t.machine.mem.readLE (a.frames + BitVec.ofNat 64 offset) 8 =
      s.machine.mem.readLE (a.frames + BitVec.ofNat 64 offset) 8 ∧
    ∀ j, j < 8 → t.initialized (a.frames + BitVec.ofNat 64 offset + BitVec.ofNat 64 j) =
      s.initialized (a.frames + BitVec.ofNat 64 offset + BitVec.ofNat 64 j) := by
  have bytes (j : Nat) (hj : j < 8) := frame
    (a.frames + BitVec.ofNat 64 offset + BitVec.ofNat 64 j)
    (fun k low high i hi => separate k low high j hj i hi)
  exact ⟨Lower.readLE_congr _ _ _ _ (fun j hj => (bytes j hj).1), fun j hj => (bytes j hj).2⟩

theorem evaluation_preserves_other_frame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (ctx : S4Homes.Context) (context : ContextAt p image ir ctx)
    (depth : Nat) (frame : EvaluationFrame a ctx depth s t)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (other : FunctionFrame) (member : other ∈ image.allocation.frames)
    (different : other.function ≠ ir.frame.function) (offset : Nat) (slot : offset ∈ other.slots) :
    t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (other.offset + offset)) 8 =
      s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (other.offset + offset)) 8 ∧
    ∀ j, j < 8 → t.initialized (a.frames + BitVec.ofNat 64 (other.offset + offset) + BitVec.ofNat 64 j) =
      s.initialized (a.frames + BitVec.ofNat 64 (other.offset + offset) + BitVec.ofNat 64 j) := by
  apply evaluation_preserves_slot a ctx depth (other.offset + offset) s t frame
  intro k _ bound
  apply allocation_slot_separate p image.allocation static.allocation a.frames noWrap
    other ctx.frame member context.2.2.2.2.2.1 ?_ offset _ slot (temporary_is_slot ctx.frame k bound)
  intro same
  exact different ((congrArg FunctionFrame.function same).trans context.2.2.2.2.2.2.1)
theorem live_permanent (layout : FunctionFrame) (offset : Nat) (member : offset ∈ liveSlots layout) :
    offset ∈ Simulation.Expressions.permanent layout := by
  change offset ∈ (layout.homes.map (·.offset) ++
    layout.descriptors.flatMap (fun d => [d.baseOffset, d.lengthOffset])) ++ [layout.savedLink] at member
  rcases List.mem_append.mp member with first | link
  · exact List.mem_append_left _ (List.mem_append_left _ first)
  · exact List.mem_append_right _ link

theorem evaluation_liveSlotsSame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (ctx : Context) (context : ContextAt p image ir ctx) (depth : Nat)
    (frame : EvaluationFrame a ctx depth s t) : LiveSlotsSame image a ir s t := by
  obtain ⟨_, related⟩ := data
  intro owner active layout member function offset slot
  apply evaluation_preserves_slot a ctx depth (layout.offset + offset) s t frame
  intro k low high
  exact Simulation.Expressions.temp_permanent_separate p image.allocation static.allocation a related.artifactEntry.frameNoWrap
    ctx.frame layout context.2.2.2.2.2.1 member _ (getElemBang_mem ctx.frame.temporaries k high)
    offset (live_permanent layout offset slot)
theorem value_setup (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (expressions : ExpressionCorrect p image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (name : Name) (expr : Expr) (value : Value) (start finish : Nat)
    (window : Window whole (recipePrepareArgument ctx callee (.value name) (.value expr)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start)
    (evaluated : Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value) :
    ∃ home t, FragmentV1Alloc.home callee name = .ok home ∧
      Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.mem.readLE (homeAddress a callee home) 8 = valueBits value ∧
      SlotInitialized t (homeAddress a callee home) ∧
      (∀ previous ∈ callee.slots, previous ≠ home.offset →
        SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + previous))) ∧
      LiveSlotsSame image a ir s t := by
  obtain ⟨home, middleByte, homeFound, expressionWindow, storeWindow⟩ :=
    value_argument_windows whole ctx callee name expr start finish window
  have homeMember := (home_lookup callee name home homeFound).1
  have expressionSlice := expression_window_slice p candidate image static ir ctx context whole labels all bytes
    gathered pools resolved 0 expr start middleByte expressionWindow
  obtain ⟨evaluatedState, expressionSegment, endPC, bits, evaluatedData, evaluationFrame, _⟩ :=
    expressions a ir s ctx 0 expr start middleByte value context data expressionSlice pc evaluated
  obtain ⟨ghostPC, original⟩ := data
  have preserved (previous : Nat) (hp : previous ∈ callee.slots) :
      SlotSame s evaluatedState (a.frames + BitVec.ofNat 64 (callee.offset + previous)) :=
    evaluation_preserves_other_frame p candidate image static a ir s evaluatedState ctx context 0
      evaluationFrame original.artifactEntry.frameNoWrap callee member (fresh ir.frame (by simp)) previous hp
  have storeSlice := window_resolved p candidate image static whole labels all bytes
    gathered pools resolved _ middleByte finish storeWindow
  have storeCode : R3.ActionCode (slot false 0 callee home.offset)
      (compactMemoryAt false .x 0 6 (callee.offset + home.offset)) :=
    R3.action_memoryAt false .x 0 6 (callee.offset + home.offset)
  obtain ⟨finishAt, aligned, _, instructions⟩ := ActionSliceAt.code image labels all _ middleByte finish _ storeCode storeSlice
  have snapshot : evaluatedState.entry.input = a := by
    obtain ⟨_, related⟩ := evaluatedData
    exact related.snapshot.1
  have located := Simulation.Expressions.located_slice image a evaluatedState middleByte _
    (compactMemoryAt_linear _ _ _ _ _) instructions aligned snapshot endPC
  obtain ⟨t, same, storeSegment, storedData, stored, initialized⟩ :=
    encoded_argument_store p candidate image static a ir evaluatedState evaluatedData callee member fresh
      home.offset (home_is_slot callee home homeMember) 0 (by decide) located
  refine ⟨home, t, homeFound, expressionSegment.trans storeSegment, storedData,
    ?_, stored.trans bits, initialized, ?_, ?_⟩
  · rw [same, Word.execute_machine,
      linear_pc _ _ (compactMemoryAt_linear _ _ _ _ _), endPC, finishAt]
    rw [BitVec.ofNat_add, BitVec.add_assoc]
  · intro previous hp different
    have base : evaluatedState.machine.x 6 = a.frames := by
      obtain ⟨_, related⟩ := evaluatedData
      exact related.frameBase
    have afterStore : SlotSame evaluatedState t (a.frames + BitVec.ofNat 64 (callee.offset + previous)) := by
      rw [same]
      exact store_slotSame a evaluatedState 0 _ _ base (by decide)
        (allocation_local_slot_separate p image.allocation static.allocation a.frames original.artifactEntry.frameNoWrap
          callee member previous home.offset hp (home_is_slot callee home homeMember) different)
    exact slotSame_trans s evaluatedState t _ (preserved previous hp) afterStore
  · have expressionSame := evaluation_liveSlotsSame p candidate image static a ir s evaluatedState
      ⟨ghostPC, original⟩ ctx context 0 evaluationFrame
    intro owner active layout lm function offset slot
    have base : evaluatedState.machine.x 6 = a.frames := by obtain ⟨_, related⟩ := evaluatedData; exact related.frameBase
    have storeSame : SlotSame evaluatedState t (a.frames + BitVec.ofNat 64 (layout.offset + offset)) := by
      rw [same]
      apply store_slotSame a evaluatedState 0 _ _ base (by decide)
      apply allocation_slot_separate p image.allocation static.allocation a.frames original.artifactEntry.frameNoWrap
        layout callee lm member ?_ offset home.offset (live_is_slot layout offset slot) (home_is_slot callee home homeMember)
      intro equal
      exact fresh owner active ((congrArg FunctionFrame.function equal.symm).trans function)
    exact slotSame_trans s evaluatedState t _ (expressionSame owner active layout lm function offset slot) storeSame
theorem value_home_direct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (fn : Function) (lookup : p.function fn.name = .ok fn)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = fn.name)
    (name : Name) (value : Param.value name ∈ fn.params) (home : Home)
    (found : FragmentV1Alloc.home layout name = .ok home) : home.indirect = false := by
  have fnMember := (lookup_function lookup).1
  have hm := home_lookup layout name home found
  have checked := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnMember function.symm
  have indirect := (checked.2.2.1 home hm.1).1
  rw [hm.2] at indirect
  exact indirect.trans (value_not_inout fn name (validated_parameter_names p fn static.valid fnMember) value)
theorem home_offsets_ne (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (left right : Home) (hl : left ∈ layout.homes) (hr : right ∈ layout.homes)
    (different : left.name ≠ right.name) : left.offset ≠ right.offset := by
  intro equal
  have same := home_offset_unique p image.allocation static.allocation layout member left right hl hr equal
  exact different (congrArg Home.name same)
theorem value_prepared_impl (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (expressions : ExpressionCorrect p image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (fn : Function) (lookup : p.function fn.name = .ok fn)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames) (function : callee.function = fn.name)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (before after : Prepared) (name : Name) (expr : Expr)
    (param : Param.value name ∈ fn.params)
    (source : prepareArg ir.frame before (.value name) (.value expr) = .ok after)
    (invariant : SourcePrepared fn ir.state.nextCell ir.frame ir.state before)
    (ready : PreparedBindings image a ir callee before s) (start finish : Nat)
    (window : Window whole (recipePrepareArgument ctx callee (.value name) (.value expr)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start)
    (callerBound : ∀ binding ∈ ir.frame.bindings, binding.cell < ir.state.nextCell) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      PreparedBindings image a ir callee after t ∧ LiveSlotsSame image a ir s t ∧
      DescriptorSlotsSame a callee s t := by
  cases argumentTransfer ir.frame before after (.value name) (.value expr) source with
  | value dst arg value state unsupplied evaluated written =>
    have notSupplied : name ∉ before.supplied := by simpa using unsupplied
    have evaluation : Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value := by
      rw [← eval_cells ir.frame before.state ir.state
        (fun binding member => invariant.oldCells binding.cell (callerBound binding member)) expr]
      exact evaluated
    obtain ⟨home, t, homeFound, segment, tData, tPC, bits, initialized, preserved, live⟩ :=
      value_setup p candidate image static expressions a ir s ctx context data whole labels all bytes gathered pools resolved
        callee member fresh name expr value start finish window pc evaluation
    obtain ⟨target, targetFound, targetMember, targetName, typed, stateEq⟩ :=
      write_effect before.callee before.state state name value written
    have hm := home_lookup callee name home homeFound
    have homeType := formal_home_type p candidate image static fn (lookup_function lookup).1 callee member function
      before.callee invariant.declarations invariant.names target targetMember home hm.1 (hm.2.trans targetName.symm)
    have direct := value_home_direct p candidate image static fn lookup callee member function name param home homeFound
    refine ⟨t, segment, tData, tPC, ?_, live, ?_⟩
    rotate_left
    · intro descriptor dm
      have slots := live_descriptor callee descriptor dm
      have separate := home_descriptor_ne p image.allocation static.allocation callee member home hm.1 descriptor dm
      exact ⟨preserved descriptor.baseOffset (live_is_slot callee _ slots.1) (Ne.symm separate.1),
        preserved descriptor.lengthOffset (live_is_slot callee _ slots.2) (Ne.symm separate.2)⟩
    intro binding bindingMember supplied
    rcases List.mem_cons.mp supplied with sameName | supplied
    · have same := key_injective (·.decl.name) before.callee.bindings invariant.names binding target
        bindingMember targetMember (sameName.trans targetName.symm)
      subst binding
      apply value_ready image a ir callee state t target home hm.1 (hm.2.trans targetName.symm) homeType
        (home_scalar p candidate image static callee member home hm.1) direct
        value ?_ typed initialized bits
      rw [stateEq]
      simp only [State.setCell, ite_true]
    · have differentName : binding.decl.name ≠ name := by
        intro same
        exact notSupplied (same ▸ supplied)
      have differentCell : binding.cell ≠ target.cell := by
        intro same
        have bindingEq := key_injective (·.cell) before.callee.bindings invariant.cells binding target
          bindingMember targetMember same
        exact differentName ((congrArg (fun binding : Binding => binding.decl.name) bindingEq).trans targetName)
      apply ReadyBinding.transport image a ir callee before.state state s t binding
        (ready binding bindingMember supplied) ?_ ?_
      · rw [stateEq]
        simp only [State.setCell, if_neg differentCell]
      · intro previous previousMember previousName
        apply preserved previous.offset (home_is_slot callee previous previousMember)
        apply home_offsets_ne p candidate image static callee member previous home previousMember hm.1
        rw [previousName, hm.2]
        exact differentName

#print axioms value_prepared_impl
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
