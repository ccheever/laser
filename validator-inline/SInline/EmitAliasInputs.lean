import SInline.EmitAlias

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — recover source aliases through an arbitrary caller state prefix.
namespace SInline.EmitAlias
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open S4Shape.V2 S4Shape.V2.RootMemory.DirectEmit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem emit_bundle (stateName : Name) (bundle : StateBundle c stateName slots) :
    StateBundle (S4Shape.V2.RootMemory.DirectEmit.emitCallee a c slots kind begin finish col) "s@989" slots := by
  have rootBound := bundle.2.2.2.2
  have different : c.state.nextCell ≠ slots.root := by omega
  have differentAdd : ∀ i, c.state.nextCell+i ≠ slots.root := by intro i; omega
  refine ⟨?_,?_,bundle.2.2.1,?_,by change slots.root < c.state.nextCell+12; omega⟩
  · simp [rootBindings,S4Shape.V2.RootMemory.DirectEmit.emitCallee,S4Shape.V2.RootMemory.DirectEmit.emitFrame,S4Shape.V2.RootMemory.DirectEmit.emit_bindings_layout,S4Shape.V2.RootMemory.DirectEmit.emitLayout,LexState.names,
      Frame.binding,distinct,List.eraseDups_cons,different,differentAdd,Ne.symm different,
      stateBindings,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · intro pair member
    simp only [LexState.names,stateBindings,List.zip_cons_cons,List.zip_nil_right,
      List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals rfl
  · intro cell member
    have bound := bundle.2.2.2.1 cell member
    change cell < c.state.nextCell+12
    omega

theorem emit_holds (stateName : Name) (bundle : StateBundle c stateName slots) (holds : slots.Holds c.state s) :
    slots.Holds (S4Shape.V2.RootMemory.DirectEmit.emitState c kind begin finish col) s := by
  have bounds := bundle.2.2.2.1
  have bound0 := bounds slots.ntok (by simp [StateSlots.cells])
  have bound1 := bounds slots.nref (by simp [StateSlots.cells])
  have bound2 := bounds slots.depth (by simp [StateSlots.cells])
  have bound3 := bounds slots.line (by simp [StateSlots.cells])
  have bound4 := bounds slots.base (by simp [StateSlots.cells])
  have bound5 := bounds slots.seen (by simp [StateSlots.cells])
  have bound6 := bounds slots.first (by simp [StateSlots.cells])
  have bound7 := bounds slots.second (by simp [StateSlots.cells])
  have outside (cell : Nat) (bound : cell < c.state.nextCell) :
      cell ≠ c.state.nextCell ∧ ∀ i, cell ≠ c.state.nextCell+i := by
    exact ⟨by omega,by intro i; omega⟩
  simpa only [StateSlots.Holds,S4Shape.V2.RootMemory.DirectEmit.emitState,State.setCell,
    (outside _ bound0).1,(outside _ bound0).2,(outside _ bound1).1,(outside _ bound1).2,(outside _ bound2).1,(outside _ bound2).2,(outside _ bound3).1,(outside _ bound3).2,(outside _ bound4).1,(outside _ bound4).2,(outside _ bound5).1,(outside _ bound5).2,(outside _ bound6).1,(outside _ bound6).2,(outside _ bound7).1,(outside _ bound7).2,ite_false] using holds

theorem emit_inputs (stateName : Name) (bundle : StateBundle c stateName slots) (holds : slots.Holds c.state s) :
    Inputs (S4Shape.V2.RootMemory.DirectEmit.emitCallee a c slots kind begin finish col)
      ([("kind@937",u32 kind),("begin@948",u64 begin),("end@961",u64 finish),("col@972",u64 col)] ++ s.values "s@989") := by
  have stateInputs := (emit_bundle stateName (a := a) (kind := kind) (begin := begin) (finish := finish) (col := col) bundle).inputs
    (emit_holds stateName bundle holds)
  intro nv member
  rcases List.mem_append.mp member with scalar | state
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at scalar
    rcases scalar with rfl | rfl | rfl | rfl
    all_goals
      simp [S4Shape.V2.RootMemory.DirectEmit.emitCallee,S4Shape.V2.RootMemory.DirectEmit.emitFrame,S4Shape.V2.RootMemory.DirectEmit.emit_bindings_layout,S4Shape.V2.RootMemory.DirectEmit.emitLayout,Frame.read,Frame.binding,S4Shape.V2.RootMemory.DirectEmit.emitState,
        State.setCell,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · exact stateInputs nv state


#print axioms emit_inputs
end SInline.EmitAlias
