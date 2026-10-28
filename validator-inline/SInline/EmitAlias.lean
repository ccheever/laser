import S4Shape.V2.RootMemory.DirectEmitRun

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — one alias restoration proof covers emit in both callers and all seven sites.
namespace SInline.EmitAlias
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open S4Shape.V2 S4Shape.V2.RootMemory.DirectEmit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem restored (callerFunction : Function) (stateName : Name) (a : EntryInput) (c t stopped : Config) (slots : StateSlots)
    (s : LexState) (kind begin finish col used : Nat) (live : LiveFrame callerFunction c)
    (bundle : StateBundle c stateName slots) (beforeInputs : Inputs c (s.values stateName))
    (afterInputs : Inputs t (({ s with ntok := s.ntok+used }).values stateName))
    (frame : t.frame = c.frame) (callers : t.callers = c.callers) (state : stopped.state = t.state)
    (effect : Effect shapeEmit (S4Shape.V2.RootMemory.DirectEmit.emitEntry a c slots kind begin finish col) stopped
      (TokenRange a s.ntok used) ["s@989.ntok"]) :
    Effect callerFunction c t (TokenRange a s.ntok used) [(stateName++".ntok")] ∧
      (∀ name, name ≠ (stateName++".ntok") → t.frame.read t.state name = c.frame.read c.state name) := by
  have next : c.state.nextCell+12 ≤ t.state.nextCell := by simpa only [state,S4Shape.V2.RootMemory.DirectEmit.emitEntry,S4Shape.V2.RootMemory.DirectEmit.emitCallee,S4Shape.V2.RootMemory.DirectEmit.emitState,State.setCell] using effect.2.2.1
  have restoredBundle : StateBundle t stateName slots := bundle.after frame (by omega)
  have beforeHolds := bundle.holds beforeInputs
  have afterHolds := restoredBundle.holds afterInputs
  have oldCells (cell : Nat) (lower : cell < c.state.nextCell) (notNtok : cell ≠ slots.ntok) :
      t.state.cells cell = c.state.cells cell := by
    by_cases eq1 : cell = slots.nref
    · subst cell; exact afterHolds.2.1.trans beforeHolds.2.1.symm
    by_cases eq2 : cell = slots.depth
    · subst cell; exact afterHolds.2.2.1.trans beforeHolds.2.2.1.symm
    by_cases eq3 : cell = slots.line
    · subst cell; exact afterHolds.2.2.2.1.trans beforeHolds.2.2.2.1.symm
    by_cases eq4 : cell = slots.base
    · subst cell; exact afterHolds.2.2.2.2.1.trans beforeHolds.2.2.2.2.1.symm
    by_cases eq5 : cell = slots.seen
    · subst cell; exact afterHolds.2.2.2.2.2.1.trans beforeHolds.2.2.2.2.2.1.symm
    by_cases eq6 : cell = slots.first
    · subst cell; exact afterHolds.2.2.2.2.2.2.1.trans beforeHolds.2.2.2.2.2.2.1.symm
    by_cases eq7 : cell = slots.second
    · subst cell; exact afterHolds.2.2.2.2.2.2.2.trans beforeHolds.2.2.2.2.2.2.2.symm
    have outside : ∀ binding ∈ (S4Shape.V2.RootMemory.DirectEmit.emitEntry a c slots kind begin finish col).frame.bindings, binding.cell ≠ cell := by
      change ∀ binding ∈ S4Shape.V2.RootMemory.DirectEmit.emitBindings c.state.nextCell slots, binding.cell ≠ cell
      simp only [S4Shape.V2.RootMemory.DirectEmit.emit_bindings_layout,S4Shape.V2.RootMemory.DirectEmit.emitLayout,List.mem_cons,List.not_mem_nil,or_false,
        forall_eq_or_imp,forall_eq]
      repeat' apply And.intro
      all_goals omega
    have preserved := effect.2.2.2.2.2.2.1 cell (by change cell < c.state.nextCell+12; omega) outside
    have preserved' : t.state.cells cell = (S4Shape.V2.RootMemory.DirectEmit.emitEntry a c slots kind begin finish col).state.cells cell := by
      simpa only [state] using preserved
    exact preserved'.trans (by
      simp [S4Shape.V2.RootMemory.DirectEmit.emitEntry,S4Shape.V2.RootMemory.DirectEmit.emitCallee,S4Shape.V2.RootMemory.DirectEmit.emitState,State.setCell,
        show cell ≠ c.state.nextCell from by omega,show cell ≠ c.state.nextCell+1 from by omega,
        show cell ≠ c.state.nextCell+2 from by omega,show cell ≠ c.state.nextCell+3 from by omega])
  have ntokBinding : c.frame.binding (stateName++".ntok") =
      .ok ⟨⟨(stateName++".ntok"),.int .w64 .unsigned .size,stateName⟩,slots.ntok,slots.root⟩ :=
    bundle.lookup ⟨⟨(stateName++".ntok"),.int .w64 .unsigned .size,stateName⟩,slots.ntok,slots.root⟩ (by simp [stateBindings])
  constructor
  ·
    refine ⟨frame,callers,by omega,?_,?_,?_,?_,?_,?_⟩
    · simpa only [state,S4Shape.V2.RootMemory.DirectEmit.emitEntry,S4Shape.V2.RootMemory.DirectEmit.emitCallee,S4Shape.V2.RootMemory.DirectEmit.emitState,State.setCell] using effect.2.2.2.1
    · simpa only [state,S4Shape.V2.RootMemory.DirectEmit.emitEntry,S4Shape.V2.RootMemory.DirectEmit.emitCallee,S4Shape.V2.RootMemory.DirectEmit.emitState,State.setCell] using effect.2.2.2.2.1
    · simpa only [state,S4Shape.V2.RootMemory.DirectEmit.emitEntry,S4Shape.V2.RootMemory.DirectEmit.emitCallee,S4Shape.V2.RootMemory.DirectEmit.emitState,State.setCell] using effect.2.2.2.2.2.1
    · intro cell lower outside
      exact oldCells cell lower ((outside _ (Hoare.CoreRules.binding_member ntokBinding)).symm)
    · intro name member notMutable
      have ne : name ≠ (stateName++".ntok") := by simpa only [List.mem_singleton] using notMutable
      exact read_preserved_except live.distinct (fun b hb => (live.bounds b hb).1)
        ntokBinding frame oldCells ne
    · simpa only [state,S4Shape.V2.RootMemory.DirectEmit.emitEntry,S4Shape.V2.RootMemory.DirectEmit.emitCallee,S4Shape.V2.RootMemory.DirectEmit.emitState,State.setCell] using effect.2.2.2.2.2.2.2.2
  · intro name ne
    exact read_preserved_except live.distinct (fun b hb => (live.bounds b hb).1)
      ntokBinding frame oldCells ne


#print axioms restored
end SInline.EmitAlias
