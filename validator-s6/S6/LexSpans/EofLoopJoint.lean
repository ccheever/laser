import S6.LexSpans.EofRange

/-!
[inferred] The final dedent loop runs the real source range from one, restores
j, and leaves one existing credit for the actual EOF emit.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete paired EOF dedent range.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
open Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem eof_loop_source_joint (helpers : Joint.HelpersReady) (ready : Eof.Ready a c state count a.n count)
    (view : RootView a c scope state count) (inputs : Inputs c (Eof.loopEnv a state count a.n 1)) (enabled : state.nref=0) :
    ∃ t final, Checked lexerS3 a Eof.dedents c .normal [] t ∧ Effect lexSpansFn c t (rootWrites a) ∧
      Eof.Ready a t (Eof.emitted state (count-1)) count a.n 1 ∧ RootView a t final (Eof.emitted state (count-1)) count ∧
      ScanLine.Prefix fullLayouts fullProgram [.forRange "j" (.num .size 1) (.var "count") [eofEmitSource 8]] scope .normal final := by
  let entered := {c with todo := .loopHead eofRange.prep eofRange.cond eofRange.ann eofRange.body none::c.todo}
  let old := (scope.context.locals.find? (·.1 == "j")).map Prod.snd
  have initial : EofPair a state count entered scope 1 := by
    refine ⟨?_,?_,?_,Nat.le_refl _⟩
    · simpa only [eofAt_one,Nat.sub_add_cancel ready.stack.1] using ready.todo entered.todo
    · simpa only [eofAt_one] using view.with_todo (todo := entered.todo)
    · simpa only [eofAt_one,entered,Inputs] using inputs
  obtain ⟨t,middle,path,todo,pair,sourceRange⟩ := range_loop_joint a eofRange 1 count ready.stack.2.1 "j" [eofEmitSource 8] old eofProtected
    (by decide) (by simp [eofProtected,RootSplit.Structural.keep,LaserFragment.fn_935,paramNames]) (EofPair a state count)
    (fun c sc i pair => pair.ready.live)
    (fun c sc i pair => by intro nv member; exact pair.inputs nv (List.mem_append_left _ member))
    (fun c t sc i pair path effect => eof_pair_local pair path effect)
    (fun c sc i rest rank pair more index todo => eof_pair_body helpers pair enabled more todo)
    entered scope 1 none c.todo initial (Nat.le_refl _) ready.stack.1 (Or.inl rfl) rfl
  have entryPath : Path a {c with todo := .stmt Eof.dedents::c.todo} entered := Split.Path.todoStep a (Split.live_todo ready.live _) rfl
  have whole := entryPath.trans path
  have checked : Checked lexerS3 a Eof.dedents c .normal [] t :=
    ⟨whole.count,.normal whole.steps todo whole.effect.2.1,whole.safe,whole.immutable⟩
  let final := restoreScope middle "j" old
  have restored : S6.ScanLine.LocalEffect ["j"] middle final := restore_scope_effect
  have finalView := pair.view.local restored (by decide) (by decide) (by decide) (by
    intro name member; simp [parameterNames] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> simp)
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram [.forRange "j" (.num .size 1) (.var "count") [eofEmitSource 8]] scope .normal final :=
    Prefix.forRange (ExprPath.num (k := .size) (n := 1) (by decide)) (ExprPath.var view.countRead)
      (by decide) (by have := ready.stack.2.1; omega) sourceRange
  exact ⟨t,final,checked,whole.effect,by simpa only [Nat.sub_self,Nat.zero_add,eofAt] using pair.ready,finalView,sourcePath⟩

#print axioms eof_loop_source_joint
end S6.LexSpans
