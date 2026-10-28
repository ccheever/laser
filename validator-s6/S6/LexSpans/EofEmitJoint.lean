import S6.LexSpans.EofScalarExact
import S6.LexSpans.RootRest
import Validator.Showcase.LexerCore.RootEof.Scalar

/-!
[inferred] EOF structural emissions use the actual root emit_fields joint at
n/n/1, preserving full source correspondence and spending one existing credit.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual paired EOF emit call.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
open Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem RootView.eof_local (view : RootView a c scope state count)
    (ready : Eof.Ready a t state count a.n available)
    (effect : Hoare.CoreRules.LocalEffect c.frame readonly c.state t.state) : RootView a t scope state count :=
  view.at_ir ready.current ready.consumedRead
    ⟨effect.2.1.trans view.heap.1,effect.2.2.1.trans view.heap.2⟩

def eofEmitSource (kind : Nat) : Surface.Stmt := .invoke "emit" (emitArgs (.num .u32 kind) (.var "n") (.var "n") (.num .size 1))

theorem eof_emit_source_joint (helpers : Joint.HelpersReady) (ready : Eof.Ready a c state count a.n available)
    (view : RootView a c scope state count) (arg0 arg1 arg2 arg3 : Name) (site : Site) (kind : Nat)
    (arguments : Inputs c [(arg0,u32 kind),(arg1,u64 a.n),(arg2,u64 a.n),(arg3,u64 1)])
    (kindBound : kind≤41) (enabled : state.nref=0) (space : 1≤available) :
    ∃ t final, Checked lexerS3 a (.call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),
      .value (.local arg2),.value (.local arg3),.inout (LexState.names "s@5117")] site) c .normal [] t ∧
      Eof.Ready a t (Eof.emitted state 1) count a.n (available-1) ∧ Effect lexSpansFn c t (rootWrites a) ∧
      RootView a t final (Eof.emitted state 1) count ∧
      (∀ name,name≠"s@5117.ntok" → t.frame.read t.state name=c.frame.read c.state name) ∧
      ScanLine.Prefix fullLayouts fullProgram [eofEmitSource kind] scope .normal final := by
  have nPath : ExprPath fullLayouts fullProgram (.var "n") (emitBorrow scope) (Val.nat .size a.n) (emitBorrow scope) :=
    ExprPath.var (emit_borrow_scalar view.params.n)
  obtain ⟨t,final,checked,effect,after,stack,reads,body,other,loans,readonly⟩ := root_emit_joint helpers view ready.stack
    kind a.n a.n 1 available arg0 arg1 arg2 arg3 site ready.credit kindBound (Nat.le_refl _) (Nat.le_refl _)
    (by omega) (by simp) (by intro _; exact space) arguments
    (ExprPath.num (k := .u32) (n := kind) (by change kind≤4294967295; omega)) nPath nPath
    (ExprPath.num (k := .size) (n := 1) (by decide))
  have stateEq : RootSplit.Structural.emitted state=Eof.emitted state 1 := by simp [RootSplit.Structural.emitted,Eof.emitted,enabled]
  have credit : Credit a (Eof.emitted state 1).ntok (available-1) := by
    refine ⟨?_,ready.credit.2⟩
    have := ready.credit.1
    simp only [Eof.emitted]
    omega
  have outputBound : state.ntok+1≤2*a.n+1 := by have := ready.credit.1; omega
  have afterView : RootView a t final (Eof.emitted state 1) count := by simpa only [stateEq] using after
  have afterReady : Eof.Ready a t (Eof.emitted state 1) count a.n (available-1) :=
    ⟨afterView.ir,stack,afterView.irConsumed,credit⟩
  exact ⟨t,final,checked,afterReady,effect.weaken (fun _ wrote => RootSplit.Structural.token_writes_root
    (by simpa only [enabled,ite_true] using outputBound) wrote),afterView,reads,body⟩

#print axioms eof_emit_source_joint
end S6.LexSpans
