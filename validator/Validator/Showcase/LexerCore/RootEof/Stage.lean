import Validator.Showcase.LexerCore.RootEof.Finish

/-!
[inferred] The final conditional chooses the emission path only with zero
refusals. All other cases retain initialized output prefixes and suppress EOF.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — EOF suppression and initialized final resources.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem Ready.shrink (ready : Ready a c s count consumed available) (bound : smaller ≤ available) :
    Ready a c s count consumed smaller := by
  refine ⟨ready.current,ready.stack,ready.consumedRead,?_⟩
  rcases ready.credit with ⟨credit,capacity⟩
  exact ⟨by omega,capacity⟩

theorem conditional_test (a : EntryInput) (c : Config) (s : LexState) (count consumed : Nat)
    (agree : CoreRules.Symbolic.Agrees c.frame c.state (preparedEnv a s count consumed))
    (bound : s.nref ≤ 20) :
    evalBool c.frame c.state test = .ok (decide (s.nref = 0)) := by
  have nrefBound : s.nref < 2^64 := by omega
  have eq : evalBinary .eq .unsigned (u64 s.nref) (u64 0) = .ok (.bool (decide (s.nref = 0))) := by
    simpa [u64,CoreRules.bits_beq,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt nrefBound] using
      CoreRules.unsigned_eq .w64 (BitVec.ofNat 64 s.nref) (BitVec.ofNat 64 0)
  simp only [u64] at eq
  have symbolic : CoreRules.Symbolic.eval (preparedEnv a s count consumed) CoreRules.Symbolic.noLengths test =
      .ok (.bool (decide (s.nref = 0))) := by
    simp [test_shape,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,preparedEnv,u64,eq,
      Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  unfold evalBool
  rw [CoreRules.Symbolic.eval_sound agree (CoreRules.Symbolic.noLengths_sound c.frame c.state) _ _ symbolic]
  rfl

theorem eof_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (s : LexState) (count consumed : Nat) (ready : Ready a c s count consumed count)
    (line : s.line ≤ a.n) :
    ∃ t next, CoreRules.Checked lexerS3 a eof c .normal [] t ∧ Ready a t next count consumed 0 ∧
      next.nref = s.nref ∧ Effect LaserFragment.fn_935 c t (rootWrites a) := by
  obtain ⟨p,prepared,pReady,pEffect,pAgree⟩ := scalar
    (c := { c with todo := .branch test success .skip :: c.todo }) (ready.todo _) ready.reads
    (preparation_exec a s count consumed) rfl rfl ready.bounded ready.credit (by
      simp [preparedEnv,inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have tested := conditional_test a p s count consumed pAgree ready.bounded.2.1
  by_cases enabled : s.nref = 0
  · obtain ⟨t,next,checked,tReady,nref,effect⟩ := success_checked a helpers { p with todo := c.todo }
      s count consumed (pReady.todo _) line enabled
    have check : evalBool p.frame p.state test = .ok true := by simpa [enabled] using tested
    exact ⟨t,next,by simpa only [eof_shape] using CoreRules.checked_ite test prepared check checked,
      tReady,nref,pEffect.trans effect⟩
  · have check : evalBool p.frame p.state test = .ok false := by simpa [enabled] using tested
    have skipped := CoreRules.checked_skip lexerS3 a { p with todo := c.todo }
    refine ⟨{ p with todo := c.todo },s,?_,(pReady.todo _).shrink (Nat.zero_le _),rfl,pEffect⟩
    simpa only [eof_shape] using CoreRules.checked_ite test prepared check skipped

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
