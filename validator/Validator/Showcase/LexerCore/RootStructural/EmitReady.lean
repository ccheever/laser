import Validator.Showcase.LexerCore.RootStructural.EmitCall
import Validator.Showcase.LexerCore.RootStructural.EmitLayout

/-!
[inferred] The borrowed emit frame preserves caller cell identities. Temporary
cells remain fresh; only the four copied arguments occupy new initialized cells.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — initialized borrowed roots and fresh temporaries.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.RootEmit
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem emit_ready (a : EntryInput) (c : Config) (slots : StateSlots) (s : LexState)
    (kind begin finish col : Nat) (bundle : StateBundle c "s@5117" slots)
    (holds : slots.Holds c.state s)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (currentRank : 0 < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    FrameReady LaserFragment.fn_933 (emitCallee a c slots kind begin finish col) := by
  have bound0 := bundle.2.2.2.1 slots.ntok (by simp [StateSlots.cells])
  have bound1 := bundle.2.2.2.1 slots.nref (by simp [StateSlots.cells])
  have bound2 := bundle.2.2.2.1 slots.depth (by simp [StateSlots.cells])
  have bound3 := bundle.2.2.2.1 slots.line (by simp [StateSlots.cells])
  have bound4 := bundle.2.2.2.1 slots.base (by simp [StateSlots.cells])
  have bound5 := bundle.2.2.2.1 slots.seen (by simp [StateSlots.cells])
  have bound6 := bundle.2.2.2.1 slots.first (by simp [StateSlots.cells])
  have bound7 := bundle.2.2.2.1 slots.second (by simp [StateSlots.cells])
  have rootBound := bundle.2.2.2.2
  have pairwise := bundle.2.2.1
  simp only [StateSlots.cells,List.pairwise_cons] at pairwise
  simp only [List.mem_cons,List.not_mem_nil,or_false,forall_eq_or_imp,forall_eq] at pairwise
  simp only [List.Pairwise.nil,forall_const,false_implies,and_true,true_and,and_assoc] at pairwise
  rcases pairwise with ⟨h01,h02,h03,h04,h05,h06,h07,h12,h13,h14,h15,h16,h17,
    h23,h24,h25,h26,h27,h34,h35,h36,h37,h45,h46,h47,h56,h57,h67⟩
  have oldNotFresh (cell : Nat) (bound : cell < c.state.nextCell) :
      cell ≠ c.state.nextCell ∧ ∀ i, cell ≠ c.state.nextCell+i := by
    exact ⟨by omega,by intro i; omega⟩
  have ne0 := oldNotFresh _ bound0
  have ne1 := oldNotFresh _ bound1
  have ne2 := oldNotFresh _ bound2
  have ne3 := oldNotFresh _ bound3
  have ne4 := oldNotFresh _ bound4
  have ne5 := oldNotFresh _ bound5
  have ne6 := oldNotFresh _ bound6
  have ne7 := oldNotFresh _ bound7
  have rootNe := oldNotFresh _ rootBound
  rcases holds with ⟨held0,held1,held2,held3,held4,held5,held6,held7⟩
  refine ⟨rfl,rfl,?_,?_,?_,?_,?_,?_,?_,?_⟩
  · rfl
  · simp (disch := omega) [emitCallee,emitFrame,emit_bindings_layout,emitLayout,LaserFragment.fn_933,List.pairwise_cons]
    repeat' apply And.intro
    all_goals omega
  · simp (disch := omega) [emitCallee,emitFrame,emit_bindings_layout,emitLayout,LaserFragment.fn_933,emitState,State.setCell,
      ne0.1,ne0.2,ne1.1,ne1.2,ne2.1,ne2.2,ne3.1,ne3.2,ne4.1,ne4.2,ne5.1,ne5.2,ne6.1,ne6.2,ne7.1,ne7.2,
      held0,held1,held2,held3,held4,held5,held6,held7,fresh,u64,u32,Ty.accepts,BEq.beq,instBEqWidth.beq]
    repeat' apply And.intro
    all_goals omega
  · simp (disch := omega) [emitCallee,emitFrame,emit_bindings_layout,emitLayout,LaserFragment.fn_933,rootNe.1,rootNe.2,Ne.symm rootNe.1]
    repeat' apply And.intro
    all_goals omega
  · simp (disch := omega) [emitCallee,emitFrame,emit_bindings_layout,emitLayout,LaserFragment.fn_933,paramNames,LexState.names,
      Frame.read,Frame.binding,List.find?,emitState,State.setCell,
      ne0.1,ne0.2,ne1.1,ne1.2,ne2.1,ne2.2,ne3.1,ne3.2,ne4.1,ne4.2,ne5.1,ne5.2,ne6.1,ne6.2,ne7.1,ne7.2,held0,held1,held2,held3,held4,held5,held6,held7,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · simp (disch := omega) [emitCallee,emitFrame,emit_bindings_layout,emitLayout,LaserFragment.fn_933,paramNames,LexState.names,
      emitState,State.setCell,fresh]
  · intro cell lower
    change c.state.nextCell+40 ≤ cell at lower
    change (emitState c kind begin finish col).cells cell = none
    simp [emitState,State.setCell,show cell ≠ c.state.nextCell from by omega,
      show cell ≠ c.state.nextCell+1 from by omega,show cell ≠ c.state.nextCell+2 from by omega,
      show cell ≠ c.state.nextCell+3 from by omega,fresh cell (by omega)]
  · intro caller member
    change caller ∈ ⟨c.frame,c.todo,[]⟩::c.callers at member
    rcases List.mem_cons.mp member with rfl | member
    · exact currentRank
    · exact callerRanks caller member

#print axioms emit_ready
end Validator.Showcase.FragmentV1.Lexer.RootSplit.RootEmit
