import S6.LexSpans.EofSuccessJoint
import S6.LexSpans.OutputView
import S6.LexSpans.Syntax
import Validator.Showcase.LexerCore.RootEof.Stage

/-!
[inferred] EOF emits only with zero refusals; that real caller has consumed=n.
Other callers retain the actual consumed value and skip the whole emit arm.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete actual EOF conditional.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
open Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem eof_source_shape : S6.LexSpans.eof = .branch (.binary .eq (.field "s" "nref") (.num .size 0)) eofSuccessSource [] := rfl

theorem OutputView.eof_local (view : OutputView a c scope state count consumed)
    (ready : Eof.Ready a t state count consumed available)
    (effect : Hoare.CoreRules.LocalEffect c.frame readonly c.state t.state) : OutputView a t scope state count consumed :=
  ⟨ready.current,view.params,view.fields,view.schema,ready.consumedRead,view.countRead,view.consumedRead,
    view.writableState,view.writableCount,view.writableConsumed,
    effect.2.1.trans view.heap.1,effect.2.2.1.trans view.heap.2⟩

theorem eof_conditional_source_joint (helpers : Joint.HelpersReady) (ready : Eof.Ready a c state count consumed count)
    (view : OutputView a c scope state count consumed) (line : state.line≤a.n)
    (full : state.nref<20 → consumed=a.n) :
    ∃ t next final, Checked lexerS3 a RootSplit.eof c .normal [] t ∧ Eof.Ready a t next count consumed 0 ∧ next.nref=state.nref ∧
      Effect lexSpansFn c t (rootWrites a) ∧ OutputView a t final next count consumed ∧
      ScanLine.Prefix fullLayouts fullProgram [S6.LexSpans.eof] scope .normal final := by
  let prepBase := {c with todo := .branch Eof.test Eof.success .skip::c.todo}
  obtain ⟨p,prepared,pReady,pEffect,pAgree,pLocal⟩ := eof_scalar_exact
    (c := prepBase) (ready.todo _) ready.reads (Eof.preparation_exec a state count consumed) rfl rfl ready.bounded ready.credit
    (by simp [Eof.preparedEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept])
  have tested := Eof.conditional_test a p state count consumed pAgree ready.bounded.2.1
  have pView := (view.with_todo (todo := prepBase.todo)).eof_local pReady pLocal
  have sourceTest : ExprPath fullLayouts fullProgram (.binary .eq (.field "s" "nref") (.num .size 0)) scope
      (.bool (decide (state.nref=0))) scope := by
    have checked := nat_eq (layouts := fullLayouts) (p := fullProgram)
      (ExprPath.field (state_read (field := "nref") view.fields (by rfl))) (ExprPath.num (k := .size) (n := 0) (by decide))
      (by change state.nref<2^64; have := ready.bounded.2.1; omega) (by decide)
    have value : (state.nref==0)=decide (state.nref=0) := by apply Bool.eq_iff_iff.mpr; simp
    simpa only [value] using checked
  by_cases enabled : state.nref=0
  · have sameConsumed : consumed=a.n := full (by omega)
    subst consumed
    obtain ⟨t,next,final,checked,tReady,nref,effect,finalView,sourceSuccess⟩ := eof_success_source_joint helpers
      (pReady.todo c.todo) ((pView.with_todo (todo := c.todo)).root) line enabled
    have actual : evalBool p.frame p.state Eof.test = .ok true := by simpa [enabled] using tested
    have sourcePath : ScanLine.Prefix fullLayouts fullProgram [S6.LexSpans.eof] scope .normal final := by
      rw [eof_source_shape]
      exact Prefix.branch (by simpa only [enabled,decide_true] using sourceTest) (by simpa only [ite_true,List.append_nil] using sourceSuccess)
    exact ⟨t,next,final,by simpa only [Eof.eof_shape] using checked_ite Eof.test prepared actual checked,
      tReady,nref,pEffect.trans effect,finalView.output,sourcePath⟩
  · let next := {p with todo := c.todo}
    have actual : evalBool p.frame p.state Eof.test = .ok false := by simpa [enabled] using tested
    have checked := checked_ite Eof.test prepared actual (checked_skip lexerS3 a next)
    have sourcePath : ScanLine.Prefix fullLayouts fullProgram [S6.LexSpans.eof] scope .normal scope := by
      rw [eof_source_shape]
      exact Prefix.branch (by simpa only [enabled,decide_false] using sourceTest) Prefix.nil
    exact ⟨next,state,scope,by simpa only [Eof.eof_shape] using checked,
      (pReady.todo c.todo).shrink (Nat.zero_le _),rfl,pEffect,pView.with_todo,sourcePath⟩

#print axioms eof_conditional_source_joint
end S6.LexSpans
