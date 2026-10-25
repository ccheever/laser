import Validator.Showcase.LexerCore.RootEof.Scalar

/-!
[inferred] One frozen dedent iteration: prepare emit's arguments, consume the
helper summary, then check and increment the real range cursor.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — spend each outstanding dedent exactly once.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

abbrev emitted (s : LexState) (k : Nat) : LexState := { s with ntok := s.ntok+k }

theorem body_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (s : LexState) (count consumed i : Nat)
    (ready : Ready a c s count consumed (count-i+1))
    (reads : Inputs c (loopEnv a s count consumed i))
    (enabled : s.nref = 0) (lower : 1 ≤ i) (inside : i < count) :
    ∃ t, CoreRules.Checked lexerS3 a loopBody c .normal [] t ∧
      Ready a t (emitted s 1) count consumed (count-i) ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧
      Inputs t (loopEnv a (emitted s 1) count consumed (i+1)) := by
  let rest1 : Stmt := .seq argCol (.seq call increment)
  let argsEnv := [("$callArgument329",u64 a.n),("$callArgument328",u64 a.n),("$callArgument327",u32 8)] ++
    loopEnv a s count consumed i
  obtain ⟨p,first,pReady,pEffect,pAgree⟩ := scalar
    (c := { c with todo := .stmt rest1 :: c.todo }) (ready.todo _) reads (args_exec a s count consumed i)
    rfl rfl ready.bounded ready.credit (by
      simp [argsEnv,loopEnv,inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  let rest2 : Stmt := .seq call increment
  have pReads : Inputs p argsEnv := inputs_of_agrees pAgree (by
    simp [argsEnv,loopEnv,inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨q,second,qReady,qEffect,qAgree⟩ := scalar
    (c := { p with todo := .stmt rest2 :: c.todo }) (pReady.todo _) pReads (col_exec argsEnv)
    rfl rfl pReady.bounded pReady.credit (by
      simp [argsEnv,loopEnv,inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have arguments : Inputs q [("$callArgument327",u32 8),("$callArgument328",u64 a.n),
      ("$callArgument329",u64 a.n),("$callArgument330",u64 1)] :=
    inputs_of_agrees qAgree (by simp [argsEnv,CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨r,called,rReady,rEffect,preserved⟩ := emit helpers
    (c := { q with todo := .stmt increment :: c.todo }) (qReady.todo _)
    "$callArgument327" "$callArgument328" "$callArgument329" "$callArgument330" ⟨"lexer.lsr",323,7,[]⟩
    8 arguments (by omega) enabled (by omega)
  have called' : CoreRules.Checked lexerS3 a call { q with todo := .stmt increment :: c.todo } .normal [] r := by
    simpa only [call_shape] using called
  have loopReads : Inputs r (loopEnv a (emitted s 1) count consumed i) := by
    apply Inputs.join
    · intro nv member
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl
      all_goals
        rw [preserved _ (by simp)]
        apply qAgree
        simp [argsEnv,loopEnv,CoreRules.Symbolic.read,Option.toExcept]
    · exact rReady.reads
  let incEnv := ("$rangeCursor326",u64 i)::loopEnv a (emitted s 1) count consumed i
  have incReads : Inputs r incEnv := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact loopReads _ (by simp [loopEnv])
    · exact loopReads nv member
  have cursorBound : i ≤ 5793 := by have := ready.stack.2.1; omega
  obtain ⟨t,last,tReady,tEffect,tAgree⟩ := scalar
    (c := { r with todo := c.todo }) (rReady.todo _) incReads
    (increment_exec (loopEnv a (emitted s 1) count consumed i) i cursorBound)
    rfl rfl rReady.bounded rReady.credit (by
      simp [loopEnv,inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have finalReads : Inputs t (loopEnv a (emitted s 1) count consumed (i+1)) :=
    inputs_of_agrees tAgree (by
      simp [loopEnv,inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have checked := CoreRules.checked_seq first (CoreRules.checked_seq second (CoreRules.checked_seq called' last))
  refine ⟨t,?_,?_,(pEffect.trans qEffect).trans (rEffect.trans tEffect),finalReads⟩
  · simpa only [body_shape,rest1,rest2] using checked
  · have eq : count-i+1-1 = count-i := by omega
    simpa only [eq] using tReady

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
