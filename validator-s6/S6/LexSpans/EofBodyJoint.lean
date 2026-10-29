import S6.LexSpans.EofEmitJoint
import Validator.Showcase.LexerCore.RootEof.Scalar

/-!
[inferred] One frozen dedent iteration: prepare emit's arguments, consume the
helper summary, then check and increment the real range cursor.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual paired EOF dedent range body.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Eof
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

theorem eof_body_source_joint (helpers : Joint.HelpersReady)
    (ready : Ready a c s count a.n (count-i+1)) (view : RootView a c scope s count)
    (reads : Inputs c (loopEnv a s count a.n i))
    (enabled : s.nref = 0) (lower : 1 ≤ i) (inside : i < count) :
    ∃ t final, Hoare.CoreRules.Checked lexerS3 a RootSplit.Eof.loopBody c .normal [] t ∧
      Ready a t (emitted s 1) count a.n (count-i) ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧
      Inputs t (loopEnv a (emitted s 1) count a.n (i+1)) ∧
      RootView a t final (emitted s 1) count ∧
      BodyPath fullLayouts fullProgram [eofEmitSource 8] (put scope "j" (Val.nat .size i)) .normal final := by
  let rest1 : Validator.Showcase.FragmentV1.Stmt := .seq argCol (.seq call increment)
  let argsEnv := [("$callArgument329",u64 a.n),("$callArgument328",u64 a.n),("$callArgument327",u32 8)] ++
    loopEnv a s count a.n i
  obtain ⟨p,first,pReady,pEffect,pAgree,pLocal⟩ := eof_scalar_exact
    (c := { c with todo := .stmt rest1 :: c.todo }) (ready.todo _) reads (args_exec a s count a.n i)
    rfl rfl ready.bounded ready.credit (by
      simp [argsEnv,loopEnv,inputs,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  let rest2 : Validator.Showcase.FragmentV1.Stmt := .seq call increment
  have pReads : Inputs p argsEnv := inputs_of_agrees pAgree (by
    simp [argsEnv,loopEnv,inputs,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨q,second,qReady,qEffect,qAgree,qLocal⟩ := eof_scalar_exact
    (c := { p with todo := .stmt rest2 :: c.todo }) (pReady.todo _) pReads (col_exec argsEnv)
    rfl rfl pReady.bounded pReady.credit (by
      simp [argsEnv,loopEnv,inputs,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  have arguments : Inputs q [("$callArgument327",u32 8),("$callArgument328",u64 a.n),
      ("$callArgument329",u64 a.n),("$callArgument330",u64 1)] :=
    inputs_of_agrees qAgree (by simp [argsEnv,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  let entered := put scope "j" (Val.nat .size i)
  have enteredView := view.local (writes := ["j"]) (t := entered) (S6.ScanLine.LocalEffect.put (by simp)) (by decide) (by decide) (by decide) (by
    intro name member; simp [parameterNames] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> simp)
  have viewP := (enteredView.with_todo (todo := (.stmt rest1::c.todo))).eof_local pReady pLocal
  have viewQ := (viewP.with_todo (todo := (.stmt rest2::c.todo))).eof_local qReady qLocal
  obtain ⟨r,final,called,rReady,rEffect,rView,preserved,sourceCall⟩ := eof_emit_source_joint helpers
    (c := { q with todo := .stmt increment :: c.todo }) (qReady.todo _) (viewQ.with_todo (todo := .stmt increment::c.todo))
    "$callArgument327" "$callArgument328" "$callArgument329" "$callArgument330" ⟨"lexer.lsr",323,7,[]⟩
    8 arguments (by omega) enabled (by omega)
  have called' : Hoare.CoreRules.Checked lexerS3 a call { q with todo := .stmt increment :: c.todo } .normal [] r := by
    simpa only [call_shape] using called
  have loopReads : Inputs r (loopEnv a (emitted s 1) count a.n i) := by
    apply Inputs.join
    · intro nv member
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl
      all_goals
        rw [preserved _ (by simp)]
        apply qAgree
        simp [argsEnv,loopEnv,Hoare.CoreRules.Symbolic.read,Option.toExcept]
    · exact rReady.reads
  let incEnv := ("$rangeCursor326",u64 i)::loopEnv a (emitted s 1) count a.n i
  have incReads : Inputs r incEnv := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact loopReads _ (by simp [loopEnv])
    · exact loopReads nv member
  have cursorBound : i ≤ 5793 := by have := ready.stack.2.1; omega
  obtain ⟨t,last,tReady,tEffect,tAgree,tLocal⟩ := eof_scalar_exact
    (c := { r with todo := c.todo }) (rReady.todo _) incReads
    (increment_exec (loopEnv a (emitted s 1) count a.n i) i cursorBound)
    rfl rfl rReady.bounded rReady.credit (by
      simp [loopEnv,inputs,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  have finalReads : Inputs t (loopEnv a (emitted s 1) count a.n (i+1)) :=
    inputs_of_agrees tAgree (by
      simp [loopEnv,inputs,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  have checked := Hoare.CoreRules.checked_seq first (Hoare.CoreRules.checked_seq second (Hoare.CoreRules.checked_seq called' last))
  have finalView := (rView.with_todo (todo := c.todo)).eof_local tReady tLocal
  refine ⟨t,final,?_,?_,(pEffect.trans qEffect).trans (rEffect.trans tEffect),finalReads,finalView,sourceCall.to_path⟩
  · simpa only [body_shape,rest1,rest2] using checked
  · have eq : count-i+1-1 = count-i := by omega
    simpa only [eq] using tReady

#print axioms eof_body_source_joint
end S6.LexSpans
