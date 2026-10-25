import Validator.Showcase.LexerCore.RootStructural.EmitReturn

/-!
[inferred] Transport emit's aliased callee footprint to the root caller. Every old
caller cell except ntok is preserved, including cells outside the borrowed root.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — caller effect after an inout call.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.RootEmit
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

 theorem emit_effect_restored (a : EntryInput) (c t stopped : Config) (slots : StateSlots)
    (s : LexState) (kind begin finish col used : Nat) (live : LiveFrame LaserFragment.fn_935 c)
    (bundle : StateBundle c "s@5117" slots) (beforeInputs : Inputs c (s.values "s@5117"))
    (afterInputs : Inputs t (({ s with ntok := s.ntok+used }).values "s@5117"))
    (frame : t.frame = c.frame) (callers : t.callers = c.callers) (state : stopped.state = t.state)
    (effect : Effect LaserFragment.fn_933 (emitEntry a c slots kind begin finish col) stopped
      (TokenRange a s.ntok used) ["s@989.ntok"]) :
    Effect LaserFragment.fn_935 c t (TokenRange a s.ntok used) ["s@5117.ntok"] := by
  have next : c.state.nextCell+40 ≤ t.state.nextCell := by simpa only [state,emitEntry,emitCallee,emitState,State.setCell] using effect.2.2.1
  have restoredBundle : StateBundle t "s@5117" slots := bundle.after frame (by omega)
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
    have outside : ∀ binding ∈ (emitEntry a c slots kind begin finish col).frame.bindings, binding.cell ≠ cell := by
      change ∀ binding ∈ emitBindings c.state.nextCell slots, binding.cell ≠ cell
      simp only [emit_bindings_layout,emitLayout,List.mem_cons,List.not_mem_nil,or_false,
        forall_eq_or_imp,forall_eq]
      repeat' apply And.intro
      all_goals omega
    have preserved := effect.2.2.2.2.2.2.1 cell (by change cell < c.state.nextCell+40; omega) outside
    have preserved' : t.state.cells cell = (emitEntry a c slots kind begin finish col).state.cells cell := by
      simpa only [state] using preserved
    exact preserved'.trans (by
      simp [emitEntry,emitCallee,emitState,State.setCell,
        show cell ≠ c.state.nextCell from by omega,show cell ≠ c.state.nextCell+1 from by omega,
        show cell ≠ c.state.nextCell+2 from by omega,show cell ≠ c.state.nextCell+3 from by omega])
  have ntokBinding : c.frame.binding "s@5117.ntok" =
      .ok ⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots.ntok,slots.root⟩ :=
    bundle.lookup ⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots.ntok,slots.root⟩ (by simp [stateBindings])
  refine ⟨frame,callers,by omega,?_,?_,?_,?_,?_,?_⟩
  · simpa only [state,emitEntry,emitCallee,emitState,State.setCell] using effect.2.2.2.1
  · simpa only [state,emitEntry,emitCallee,emitState,State.setCell] using effect.2.2.2.2.1
  · simpa only [state,emitEntry,emitCallee,emitState,State.setCell] using effect.2.2.2.2.2.1
  · intro cell lower outside
    exact oldCells cell lower ((outside _ (binding_member ntokBinding)).symm)
  · intro name member notMutable
    have ne : name ≠ "s@5117.ntok" := by simpa only [List.mem_singleton] using notMutable
    exact read_preserved_except live.distinct (fun b hb => (live.bounds b hb).1)
      ntokBinding frame oldCells ne
  · simpa only [state,emitEntry,emitCallee,emitState,State.setCell] using effect.2.2.2.2.2.2.2.2

 theorem emit_read_preserved (a : EntryInput) (c t stopped : Config) (slots : StateSlots)
    (s : LexState) (kind begin finish col used : Nat) (live : LiveFrame LaserFragment.fn_935 c)
    (bundle : StateBundle c "s@5117" slots) (beforeInputs : Inputs c (s.values "s@5117"))
    (afterInputs : Inputs t (({ s with ntok := s.ntok+used }).values "s@5117"))
    (frame : t.frame = c.frame) (callers : t.callers = c.callers) (state : stopped.state = t.state)
    (effect : Effect LaserFragment.fn_933 (emitEntry a c slots kind begin finish col) stopped
      (TokenRange a s.ntok used) ["s@989.ntok"]) :
    ∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name := by
  have next : c.state.nextCell+40 ≤ t.state.nextCell := by simpa only [state,emitEntry,emitCallee,emitState,State.setCell] using effect.2.2.1
  have restoredBundle : StateBundle t "s@5117" slots := bundle.after frame (by omega)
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
    have outside : ∀ binding ∈ (emitEntry a c slots kind begin finish col).frame.bindings, binding.cell ≠ cell := by
      change ∀ binding ∈ emitBindings c.state.nextCell slots, binding.cell ≠ cell
      simp only [emit_bindings_layout,emitLayout,List.mem_cons,List.not_mem_nil,or_false,
        forall_eq_or_imp,forall_eq]
      repeat' apply And.intro
      all_goals omega
    have preserved := effect.2.2.2.2.2.2.1 cell (by change cell < c.state.nextCell+40; omega) outside
    have preserved' : t.state.cells cell = (emitEntry a c slots kind begin finish col).state.cells cell := by
      simpa only [state] using preserved
    exact preserved'.trans (by
      simp [emitEntry,emitCallee,emitState,State.setCell,
        show cell ≠ c.state.nextCell from by omega,show cell ≠ c.state.nextCell+1 from by omega,
        show cell ≠ c.state.nextCell+2 from by omega,show cell ≠ c.state.nextCell+3 from by omega])
  have ntokBinding : c.frame.binding "s@5117.ntok" =
      .ok ⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots.ntok,slots.root⟩ :=
    bundle.lookup ⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots.ntok,slots.root⟩ (by simp [stateBindings])
  intro name different
  exact read_preserved_except live.distinct (fun b hb => (live.bounds b hb).1) ntokBinding frame oldCells different

#print axioms emit_effect_restored
end Validator.Showcase.FragmentV1.Lexer.RootSplit.RootEmit
