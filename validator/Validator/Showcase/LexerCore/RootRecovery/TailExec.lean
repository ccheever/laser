import Validator.Showcase.LexerCore.RootRecovery.Fields
import Validator.Showcase.LexerCore.Rules.EnvFacts

/-!
[inferred] Scalar certificates for the refusal increment, twentieth-refusal
selection, consumed assignment and ordinary base advance.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact stop count and consumed bytes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

private theorem stop_test_shape : stopTest = .andThen (.lit (.bool true))
  (.binary .eq .unsigned (.local "$equalityLeft295") (.local "$equalityRight296")) := rfl
private theorem stop_shape : stopPart = .ite stopPrep stopTest stopBody .skip := rfl

def stopFirst : Stmt := left stopBody
def stopSecond : Stmt := left (right stopBody)
private theorem stop_first_shape : stopFirst = .assign "$assignmentRhs297" (.local "next@5638") := rfl
private theorem stop_second_shape : stopSecond = .assign "consumed@5293" (.local "$assignmentRhs297") := rfl
private theorem advance_shape : advance = .seq (.assign "$assignmentRhs319" (.local "next@5638"))
  (.assign "s@5117.base" (.local "$assignmentRhs319")) := rfl

theorem inc_exec (i : Nat) (env : CoreRules.Symbolic.Env) (index : i < 20)
    (read : CoreRules.Symbolic.read env "$compoundPlace293" = .ok (u64 i)) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames CoreRules.Symbolic.noLengths env incPart =
      .ok (("$assignmentRhs294",u64 1)::env,none) := by
  rw [incPart_shape]
  have guard := CoreRules.safe_size_add i 1 (by omega)
  simp only [u64] at read guard
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,CoreRules.Symbolic.read_cons,read,
    protected_names,decl_assignmentRhs294,guard,u64,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Value.asBool]

theorem set_ref_exec (i : Nat) (env : CoreRules.Symbolic.Env)
    (read : CoreRules.Symbolic.read env "$compoundPlace293" = .ok (u64 i))
    (one : CoreRules.Symbolic.read env "$assignmentRhs294" = .ok (u64 1)) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames CoreRules.Symbolic.noLengths env setRef =
      .ok (("s@5117.nref",u64 (i+1))::env,none) := by
  rw [setRef_shape]
  have addition : evalBinary .add .unsigned (u64 i) (u64 1) = .ok (u64 (i+1)) := by
    simpa only [u64,BitVec.ofNat_add] using CoreRules.unsigned_add .w64 (BitVec.ofNat 64 i) (BitVec.ofNat 64 1)
  simp only [u64] at read one addition
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,read,one,protected_names,decl_s_5117_nref,Width.bits,
    addition,u64,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

def stopEnv (i : Nat) (env : CoreRules.Symbolic.Env) : CoreRules.Symbolic.Env :=
  [("$equalityRight296",u64 20),("$equalityLeft295",u64 i)] ++ env

theorem stop_prep_exec (i : Nat) (env : CoreRules.Symbolic.Env)
    (read : CoreRules.Symbolic.read env "s@5117.nref" = .ok (u64 i)) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames CoreRules.Symbolic.noLengths env stopPrep =
      .ok (stopEnv i env,none) := by
  rw [stopPrep_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,CoreRules.Symbolic.read_cons,read,
    protected_names,decl_equalityLeft295,decl_equalityRight296,stopEnv,u64,Ty.accepts,Width.bits,Width.bits,
    BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem stop_condition {c : Config} (agree : CoreRules.Symbolic.Agrees c.frame c.state (stopEnv i env)) (small : i ≤ 20) :
    evalBool c.frame c.state stopTest = .ok (decide (i = 20)) := by
  have bound : i < 2^64 := by omega
  have symbolic : CoreRules.Symbolic.eval (stopEnv i env) CoreRules.Symbolic.noLengths stopTest =
      .ok (.bool (decide (i = 20))) := by
    simp [stop_test_shape,CoreRules.Symbolic.eval,CoreRules.Symbolic.read_cons,stopEnv,
      CoreRules.unsigned_eq,CoreRules.bits_beq,u64,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,
      Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  unfold evalBool
  rw [CoreRules.Symbolic.eval_sound agree (CoreRules.Symbolic.noLengths_sound c.frame c.state) _ _ symbolic]
  rfl

theorem advance_exec (next : Nat) (env : CoreRules.Symbolic.Env)
    (read : CoreRules.Symbolic.read env "next@5638" = .ok (u64 next)) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames CoreRules.Symbolic.noLengths env advance =
      .ok ([("s@5117.base",u64 next),("$assignmentRhs319",u64 next)]++env,none) := by
  rw [advance_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,CoreRules.Symbolic.read_cons,read,
    protected_names,decl_assignmentRhs319,decl_s_5117_base,u64,Ty.accepts,Width.bits,
    BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem stop_first_exec (next : Nat) (env : CoreRules.Symbolic.Env)
    (read : CoreRules.Symbolic.read env "next@5638" = .ok (u64 next)) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames CoreRules.Symbolic.noLengths env stopFirst =
      .ok (("$assignmentRhs297",u64 next)::env,none) := by
  rw [stop_first_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,read,protected_names,decl_assignmentRhs297,
    u64,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem stop_second_exec (next : Nat) (env : CoreRules.Symbolic.Env)
    (read : CoreRules.Symbolic.read env "$assignmentRhs297" = .ok (u64 next)) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames CoreRules.Symbolic.noLengths env stopSecond =
      .ok (("consumed@5293",u64 next)::env,none) := by
  rw [stop_second_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,read,protected_names,decl_consumed_5293,
    u64,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
