import Validator.Showcase.LexerCore.RootRecovery.Restore

/-!
[inferred] Take the refusal branch using the actual initialized u32 local.
The prefix is scalar-only, so all resources needed by restoration persist.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — actual recovery conditional.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

private theorem preparation_shape : preparation = .seq
  (.assign "$equalityLeft269" (.local "refusal@6753"))
  (.assign "$equalityRight270" (.lit (u32 0))) := rfl
private theorem test_shape : test = .boolNot (.andThen (.lit (.bool true))
  (.binary .eq .unsigned (.local "$equalityLeft269") (.local "$equalityRight270"))) := rfl

variable {a : EntryInput} {c : Config}

def noRecovery : Stmt := match recovery with | .ite _ _ _ no => no | _ => .skip
private theorem recovery_shape' : recovery = .ite preparation test refused noRecovery := rfl

def preparedEnv (refusal : Nat) (env : CoreRules.Symbolic.Env) : CoreRules.Symbolic.Env :=
  [("$equalityRight270",u32 0),("$equalityLeft269",u32 refusal)] ++ env

theorem preparation_exec (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames CoreRules.Symbolic.noLengths
      (commonEnv a s old count depth next refusal badCol) preparation =
      .ok (preparedEnv refusal (commonEnv a s old count depth next refusal badCol),none) := by
  rw [preparation_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,
    commonEnv,LexState.values,preparedEnv,protected_names,decl_equalityLeft269,decl_equalityRight270,
    u32,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,List.find?,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem refusal_condition (agree : CoreRules.Symbolic.Agrees c.frame c.state (preparedEnv refusal env))
    (upper : refusal ≤ 7) (nonzero : refusal ≠ 0) : evalBool c.frame c.state test = .ok true := by
  have bound : refusal < 2^32 := by omega
  have symbolic : CoreRules.Symbolic.eval (preparedEnv refusal env) CoreRules.Symbolic.noLengths test = .ok (.bool true) := by
    simp [test_shape,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,preparedEnv,
      u32,CoreRules.unsigned_eq,CoreRules.bits_beq,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,
      nonzero,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  unfold evalBool
  rw [CoreRules.Symbolic.eval_sound agree (CoreRules.Symbolic.noLengths_sound c.frame c.state) _ _ symbolic]
  rfl

theorem select_refusal (scanned : ScannedReady a c l s old depth refusal badCol) (nonzero : refusal ≠ 0) :
    ∃ t, Path a c t ∧ LiveFrame LaserFragment.fn_935 t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      CoreRules.LocalEffect c.frame protectedNames c.state t.state ∧
      Inputs t (commonEnv a s old l.header.count depth l.next refusal badCol) ∧
      t.todo = .stmt refused :: .stmt advance :: marker l.header.s.base a.n := by
  have live := scanned.2.1.2.1
  have inputs := scanned_reads scanned
  have todo : c.todo = .stmt (.ite preparation test refused noRecovery) :: .stmt advance :: marker l.header.s.base a.n := by
    simpa only [recoveryTasks,recovery_shape'] using scanned.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2
  have first := unroll_ite (a := a) live todo
  let c1 := { c with todo := .stmt preparation :: .branch test refused noRecovery :: .stmt advance :: marker l.header.s.base a.n }
  obtain ⟨p,prepared,pTodo,pFrame,pCallers,pEffect,pAgree⟩ := pure_run (c := c1)
    (Split.live_todo live _) inputs rfl (preparation_exec a s old l.header.count depth l.next refusal badCol)
  have pLive := live.local pFrame pCallers pEffect
  have pInputs : Inputs p (commonEnv a s old l.header.count depth l.next refusal badCol) :=
    inputs_of_agrees pAgree (by simp [preparedEnv,commonEnv,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have upper : refusal ≤ 7 := scanned.2.2.2.2.2.2.2.2.1
  have second := select_branch (a := a) pLive pTodo (refusal_condition pAgree upper nonzero)
  exact ⟨_,first.trans (prepared.trans second),Split.live_todo pLive _,pFrame,pCallers,pEffect,pInputs,rfl⟩

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
