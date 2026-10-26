import S4Shape.V2.ScanJoint.SitesEmitTrace
import Validator.Showcase.LexerCore.RootEof.Effect

-- @ref LLP 0002.003#118-s4-the-route — read the actual borrowed literal emit fields through the scan state bundle.
namespace S4Shape.V2.ScanJoint.Sites.Emit.Frozen
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules

set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem emit_effect_restored (a : EntryInput) (c t stopped : Config) (slots : StateSlots)
    (s : LexState) (kind begin finish col used : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (bundle : StateBundle c "s@1319" slots) (beforeInputs : Inputs c (s.values "s@1319"))
    (afterInputs : Inputs t (({ s with ntok := s.ntok+used }).values "s@1319"))
    (frame : t.frame = c.frame) (callers : t.callers = c.callers) (state : stopped.state = t.state)
    (effect : Effect LaserFragment.fn_933 (Validator.Showcase.FragmentV1.Lexer.emitEntry a c slots kind begin finish col) stopped
      (TokenRange a s.ntok used) ["s@989.ntok"]) :
    Effect LaserFragment.fn_934 c t (TokenRange a s.ntok used) ["s@1319.ntok"] ∧
      (∀ name, name ≠ "s@1319.ntok" → t.frame.read t.state name = c.frame.read c.state name) := by
  have next : c.state.nextCell+40 ≤ t.state.nextCell := by simpa only [state,Validator.Showcase.FragmentV1.Lexer.emitEntry,Validator.Showcase.FragmentV1.Lexer.emitCallee,Validator.Showcase.FragmentV1.Lexer.emitState,State.setCell] using effect.2.2.1
  have restoredBundle : StateBundle t "s@1319" slots := bundle.after frame (by omega)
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
    have outside : ∀ binding ∈ (Validator.Showcase.FragmentV1.Lexer.emitEntry a c slots kind begin finish col).frame.bindings, binding.cell ≠ cell := by
      change ∀ binding ∈ Validator.Showcase.FragmentV1.Lexer.emitBindings c.state.nextCell slots, binding.cell ≠ cell
      simp only [Validator.Showcase.FragmentV1.Lexer.emit_bindings_layout,Validator.Showcase.FragmentV1.Lexer.emitLayout,List.mem_cons,List.not_mem_nil,or_false,
        forall_eq_or_imp,forall_eq]
      repeat' apply And.intro
      all_goals omega
    have preserved := effect.2.2.2.2.2.2.1 cell (by change cell < c.state.nextCell+40; omega) outside
    have preserved' : t.state.cells cell = (Validator.Showcase.FragmentV1.Lexer.emitEntry a c slots kind begin finish col).state.cells cell := by
      simpa only [state] using preserved
    exact preserved'.trans (by
      simp [Validator.Showcase.FragmentV1.Lexer.emitEntry,Validator.Showcase.FragmentV1.Lexer.emitCallee,Validator.Showcase.FragmentV1.Lexer.emitState,State.setCell,
        show cell ≠ c.state.nextCell from by omega,show cell ≠ c.state.nextCell+1 from by omega,
        show cell ≠ c.state.nextCell+2 from by omega,show cell ≠ c.state.nextCell+3 from by omega])
  have ntokBinding : c.frame.binding "s@1319.ntok" =
      .ok ⟨⟨"s@1319.ntok",.int .w64 .unsigned .size,"s@1319"⟩,slots.ntok,slots.root⟩ :=
    bundle.lookup ⟨⟨"s@1319.ntok",.int .w64 .unsigned .size,"s@1319"⟩,slots.ntok,slots.root⟩ (by simp [stateBindings])
  constructor
  ·
    refine ⟨frame,callers,by omega,?_,?_,?_,?_,?_,?_⟩
    · simpa only [state,Validator.Showcase.FragmentV1.Lexer.emitEntry,Validator.Showcase.FragmentV1.Lexer.emitCallee,Validator.Showcase.FragmentV1.Lexer.emitState,State.setCell] using effect.2.2.2.1
    · simpa only [state,Validator.Showcase.FragmentV1.Lexer.emitEntry,Validator.Showcase.FragmentV1.Lexer.emitCallee,Validator.Showcase.FragmentV1.Lexer.emitState,State.setCell] using effect.2.2.2.2.1
    · simpa only [state,Validator.Showcase.FragmentV1.Lexer.emitEntry,Validator.Showcase.FragmentV1.Lexer.emitCallee,Validator.Showcase.FragmentV1.Lexer.emitState,State.setCell] using effect.2.2.2.2.2.1
    · intro cell lower outside
      exact oldCells cell lower ((outside _ (Hoare.CoreRules.binding_member ntokBinding)).symm)
    · intro name member notMutable
      have ne : name ≠ "s@1319.ntok" := by simpa only [List.mem_singleton] using notMutable
      exact read_preserved_except live.distinct (fun b hb => (live.bounds b hb).1)
        ntokBinding frame oldCells ne
    · simpa only [state,Validator.Showcase.FragmentV1.Lexer.emitEntry,Validator.Showcase.FragmentV1.Lexer.emitCallee,Validator.Showcase.FragmentV1.Lexer.emitState,State.setCell] using effect.2.2.2.2.2.2.2.2
  · intro name ne
    exact read_preserved_except live.distinct (fun b hb => (live.bounds b hb).1)
      ntokBinding frame oldCells ne


#print axioms emit_effect_restored
end S4Shape.V2.ScanJoint.Sites.Emit.Frozen
