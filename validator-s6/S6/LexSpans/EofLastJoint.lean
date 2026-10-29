import S6.LexSpans.EofEmitJoint
import Validator.Showcase.LexerCore.RootEof.Loop

/-!
[inferred] The reserved final token follows the dedent loop. Root count stays
unchanged; suppression skips both emissions and the line increment.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual paired final EOF emit.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Eof
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem eof_last_source_joint (helpers : Joint.HelpersReady) (ready : Ready a c s count a.n 1)
    (view : RootView a c scope s count)
    (kindRead : Inputs c [("$callArgument331",u32 9)]) (enabled : s.nref = 0) :
    ∃ t final, Hoare.CoreRules.Checked lexerS3 a last c .normal [] t ∧
      Ready a t (emitted s 1) count a.n 0 ∧ Effect LaserFragment.fn_935 c t (rootWrites a) ∧ RootView a t final (emitted s 1) count ∧
      ScanLine.Prefix fullLayouts fullProgram [eofEmitSource 9] scope .normal final := by
  let env := ("$callArgument331",u32 9)::inputs a s count a.n
  have reads : Inputs c env := kindRead.join ready.reads
  let env' := [("$callArgument333",u64 a.n),("$callArgument332",u64 a.n),("$callArgument331",u32 9)] ++
    inputs a s count a.n
  obtain ⟨p,first,pReady,pEffect,pAgree,pLocal⟩ := eof_scalar_exact
    (c := { c with todo := .stmt (.seq lastCol lastCall) :: c.todo }) (ready.todo _) reads
    (last_args_exec a s count a.n) rfl rfl ready.bounded ready.credit (by
      simp [inputs,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  have pReads : Inputs p env' := inputs_of_agrees pAgree (by
    simp [env',inputs,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨q,second,qReady,qEffect,qAgree,qLocal⟩ := eof_scalar_exact
    (c := { p with todo := .stmt lastCall :: c.todo }) (pReady.todo _) pReads (last_col_exec env')
    rfl rfl pReady.bounded pReady.credit (by
      simp [env',inputs,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  have arguments : Inputs q [("$callArgument331",u32 9),("$callArgument332",u64 a.n),
      ("$callArgument333",u64 a.n),("$callArgument334",u64 1)] :=
    inputs_of_agrees qAgree (by simp [env',Hoare.CoreRules.Symbolic.read,Option.toExcept])
  have viewP := (view.with_todo (todo := .stmt (.seq lastCol lastCall)::c.todo)).eof_local pReady pLocal
  have viewQ := (viewP.with_todo (todo := .stmt lastCall::c.todo)).eof_local qReady qLocal
  obtain ⟨t,final,called,tReady,tEffect,finalView,_,sourceCall⟩ := eof_emit_source_joint helpers (c := { q with todo := c.todo }) (qReady.todo _) (viewQ.with_todo (todo := c.todo))
    "$callArgument331" "$callArgument332" "$callArgument333" "$callArgument334" ⟨"lexer.lsr",325,5,[]⟩
    9 arguments (by omega) enabled (Nat.le_refl _)
  have checked := Hoare.CoreRules.checked_seq first (Hoare.CoreRules.checked_seq second (by
    simpa only [last_call_shape] using called))
  exact ⟨t,final,by simpa only [last_shape] using checked,tReady,pEffect.trans (qEffect.trans tEffect),finalView,sourceCall⟩


#print axioms eof_last_source_joint
end S6.LexSpans
