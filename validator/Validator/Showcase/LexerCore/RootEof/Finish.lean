import Validator.Showcase.LexerCore.RootEof.Loop

/-!
[inferred] The reserved final token follows the dedent loop. Root count stays
unchanged; suppression skips both emissions and the line increment.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual EOF control flow and final resources.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem last_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (s : LexState) (count consumed : Nat) (ready : Ready a c s count consumed 1)
    (kindRead : Inputs c [("$callArgument331",u32 9)]) (enabled : s.nref = 0) :
    ∃ t, CoreRules.Checked lexerS3 a last c .normal [] t ∧
      Ready a t (emitted s 1) count consumed 0 ∧ Effect LaserFragment.fn_935 c t (rootWrites a) := by
  let env := ("$callArgument331",u32 9)::inputs a s count consumed
  have reads : Inputs c env := kindRead.join ready.reads
  let env' := [("$callArgument333",u64 a.n),("$callArgument332",u64 a.n),("$callArgument331",u32 9)] ++
    inputs a s count consumed
  obtain ⟨p,first,pReady,pEffect,pAgree⟩ := scalar
    (c := { c with todo := .stmt (.seq lastCol lastCall) :: c.todo }) (ready.todo _) reads
    (last_args_exec a s count consumed) rfl rfl ready.bounded ready.credit (by
      simp [inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have pReads : Inputs p env' := inputs_of_agrees pAgree (by
    simp [env',inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨q,second,qReady,qEffect,qAgree⟩ := scalar
    (c := { p with todo := .stmt lastCall :: c.todo }) (pReady.todo _) pReads (last_col_exec env')
    rfl rfl pReady.bounded pReady.credit (by
      simp [env',inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have arguments : Inputs q [("$callArgument331",u32 9),("$callArgument332",u64 a.n),
      ("$callArgument333",u64 a.n),("$callArgument334",u64 1)] :=
    inputs_of_agrees qAgree (by simp [env',CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨t,called,tReady,tEffect,_⟩ := emit helpers (c := { q with todo := c.todo }) (qReady.todo _)
    "$callArgument331" "$callArgument332" "$callArgument333" "$callArgument334" ⟨"lexer.lsr",325,5,[]⟩
    9 arguments (by omega) enabled (Nat.le_refl _)
  have checked := CoreRules.checked_seq first (CoreRules.checked_seq second (by
    simpa only [last_call_shape] using called))
  exact ⟨t,by simpa only [last_shape] using checked,tReady,pEffect.trans (qEffect.trans tEffect)⟩

theorem success_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (s : LexState) (count consumed : Nat) (ready : Ready a c s count consumed count)
    (line : s.line ≤ a.n) (enabled : s.nref = 0) :
    ∃ t next, CoreRules.Checked lexerS3 a success c .normal [] t ∧
      Ready a t next count consumed 0 ∧ next.nref = s.nref ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) := by
  let lineState : LexState := { s with line := s.line+1 }
  have bounded : lineState.Bounded a := by
    rcases ready.bounded with ⟨ntok,nref,depth,_,base,seen,first,second⟩
    exact ⟨ntok,nref,depth,by dsimp [lineState]; omega,base,seen,first,second⟩
  have maxInput : a.n ≤ 16777214 := ready.current.1.1.1.1
  obtain ⟨p,leadChecked,pReady,pEffect,pAgree⟩ := scalar
    (c := { c with todo := .stmt tail :: c.todo }) (next := lineState) (ready.todo _) ready.reads
    (lead_exec a s count consumed (by omega)) rfl rfl bounded ready.credit (by
      simp [lineState,leadEnv,inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  let cursorEnv := ("$rangeStart324",u64 1)::("$rangeEnd325",u64 count)::inputs a lineState count consumed
  have cursorReads : Inputs p cursorEnv := inputs_of_agrees pAgree (by
    simp [cursorEnv,lineState,leadEnv,inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨q,cursorChecked,qReady,qEffect,qAgree⟩ := scalar
    (c := { p with todo := .stmt (.seq dedents eofKind) :: .stmt last :: c.todo }) (pReady.todo _) cursorReads
    (cursor_exec (("$rangeEnd325",u64 count)::inputs a lineState count consumed)) rfl rfl
    pReady.bounded pReady.credit (by
      simp [inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have qReads : Inputs q (loopEnv a lineState count consumed 1) := inputs_of_agrees qAgree (by
    simp [loopEnv,inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨r,loopChecked,rReady,rEffect⟩ := dedents_checked a helpers
    { q with todo := .stmt eofKind :: .stmt last :: c.todo } lineState count consumed (qReady.todo _) qReads enabled
  obtain ⟨k,kindChecked,kReady,kEffect,kAgree⟩ := scalar
    (c := { r with todo := .stmt last :: c.todo }) (rReady.todo _) rReady.reads
    (kind_exec (inputs a (emitted lineState (count-1)) count consumed)) rfl rfl
    rReady.bounded rReady.credit (by
      simp [inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have kindRead : Inputs k [("$callArgument331",u32 9)] :=
    inputs_of_agrees kAgree (by simp [CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨t,lastChecked,tReady,tEffect⟩ := last_checked a helpers { k with todo := c.todo }
    (emitted lineState (count-1)) count consumed (kReady.todo _) kindRead enabled
  have checked := CoreRules.checked_seq leadChecked
    (CoreRules.checked_seq (CoreRules.checked_seq cursorChecked (CoreRules.checked_seq loopChecked kindChecked)) lastChecked)
  exact ⟨t,_,by
    have shape : success = .seq lead tail := rfl
    simpa only [shape] using checked,tReady,rfl,
    pEffect.trans (qEffect.trans (rEffect.trans (kEffect.trans tEffect)))⟩

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
