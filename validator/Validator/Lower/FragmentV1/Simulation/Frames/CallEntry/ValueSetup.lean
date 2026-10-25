import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.ArgumentWindows
import Validator.Lower.FragmentV1.Simulation.Expressions.Complete
import Validator.Lower.FragmentV1.Simulation.Frames.ValueArgument

/-!
[inferred] The existing proved expression induction accepts the global label
windows extracted from calls. Its byte frame protects previously prepared
callee slots, and the following full-width store preserves all other slots.
-- @ref LLP 0002.003#34-producers — compose a located value argument with its actual canonical home store.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

theorem live_permanent (layout : FunctionFrame) (offset : Nat) (member : offset ∈ liveSlots layout) :
    offset ∈ Expressions.permanent layout := by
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
  exact Expressions.temp_permanent_separate p image.allocation static.allocation a related.artifactEntry.frameNoWrap
    ctx.frame layout context.2.2.2.2.1 member _ (getElemBang_mem ctx.frame.temporaries k high)
    offset (live_permanent layout offset slot)

theorem value_setup (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (name : Name) (expr : Expr) (value : Value) (start finish : Nat)
    (window : Window whole (prepareArgument ctx callee (.value name) (.value expr)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start)
    (evaluated : Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value) :
    ∃ home t, Certificate.home callee name = .ok home ∧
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
  have expressionSlice := window_resolved p candidate image static whole labels all bytes
    gathered pools resolved _ start middleByte expressionWindow
  obtain ⟨evaluatedState, expressionSegment, endPC, bits, evaluatedData, evaluationFrame, _⟩ :=
    Expressions.correct_for p candidate image static expr a ir s ctx 0 start middleByte value context data
      (Expressions.ActionSliceAt.forget image labels all _ _ _ expressionSlice) pc evaluated
  obtain ⟨ghostPC, original⟩ := data
  have preserved (previous : Nat) (hp : previous ∈ callee.slots) :
      SlotSame s evaluatedState (a.frames + BitVec.ofNat 64 (callee.offset + previous)) :=
    evaluation_preserves_other_frame p candidate image static a ir s evaluatedState ctx context 0
      evaluationFrame original.artifactEntry.frameNoWrap callee member (fresh ir.frame (by simp)) previous hp
  have storeSlice := window_resolved p candidate image static whole labels all bytes
    gathered pools resolved _ middleByte finish storeWindow
  have storeCode : ActionCode (slot false 0 callee home.offset)
      (compactMemoryAt false .x 0 6 (callee.offset + home.offset)) :=
    action_memoryAt false .x 0 6 (callee.offset + home.offset)
  obtain ⟨finishAt, aligned, _, instructions⟩ := Expressions.ActionSlice.code image _ middleByte finish _ storeCode
    (Expressions.ActionSliceAt.forget image labels all _ _ _ storeSlice)
  have snapshot : evaluatedState.entry.input = a := by
    obtain ⟨_, related⟩ := evaluatedData
    exact related.snapshot.1
  have located := Expressions.located_slice image a evaluatedState middleByte _
    (compactMemoryAt_linear _ _ _ _ _) instructions aligned snapshot endPC
  obtain ⟨t, same, storeSegment, storedData, stored, initialized⟩ :=
    encoded_argument_store p candidate image static a ir evaluatedState evaluatedData callee member fresh
      home.offset (home_is_slot callee home homeMember) located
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

#print axioms value_setup
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
