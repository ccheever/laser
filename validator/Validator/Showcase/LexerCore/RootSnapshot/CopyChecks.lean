import Validator.Showcase.LexerCore.RootStructural.Execution
import Validator.Showcase.LexerCore.RootSnapshot.Syntax

/-! [inferred] Check the actual snapshot-copy loop invariant, test and rank.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — annotations remain executed proof obligations.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def copyHeaderEnv (i count : Nat) : Env :=
  [("$rangeCursor170",u64 i),("$rangeStart168",u64 0),("$rangeEnd169",u64 count)]

theorem copy_keep_params : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ keep := by
  simp [LaserFragment.fn_935,paramNames,keep]

theorem copy_checks (c : Config) (i count : Nat) (bound : i ≤ count) (cap : count ≤ 5793)
    (inputs : Inputs c (copyHeaderEnv i count)) :
    checkClauses c.frame c.state copyAnn.invariants = .ok none := by
  have hi := inputs ("$rangeCursor170",u64 i) (by simp [copyHeaderEnv])
  have hz := inputs ("$rangeStart168",u64 0) (by simp [copyHeaderEnv])
  simp [copyAnn,copyLoop,snapshot,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,checkClauses,evalBool,FragmentV1.eval,hi,hz,u64,
    CoreRules.unsigned_ge,Value.asBool,Width.bits,BitVec.toNat_ofNat,
    Bind.bind,Except.bind,Pure.pure,Except.pure,Nat.mod_eq_of_lt (show i < 2^64 by omega)]

theorem copy_test (c : Config) (i count : Nat) (bound : i ≤ count) (cap : count ≤ 5793)
    (inputs : Inputs c (copyHeaderEnv i count)) :
    evalBool c.frame c.state copyCond = .ok (decide (i < count)) := by
  have hi := inputs ("$rangeCursor170",u64 i) (by simp [copyHeaderEnv])
  have hn := inputs ("$rangeEnd169",u64 count) (by simp [copyHeaderEnv])
  simp [copyCond,copyLoop,snapshot,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,evalBool,FragmentV1.eval,hi,hn,u64,
    CoreRules.unsigned_lt,Value.asBool,Width.bits,BitVec.toNat_ofNat,
    Bind.bind,Except.bind,Pure.pure,Except.pure,Nat.mod_eq_of_lt (show i < 2^64 by omega),
    Nat.mod_eq_of_lt (show count < 2^64 by omega)]

theorem copy_rank (c : Config) (i count : Nat) (bound : i ≤ count) (cap : count ≤ 5793)
    (inputs : Inputs c (copyHeaderEnv i count)) :
    FragmentV1.eval c.frame c.state copyAnn.rank = .ok (u64 (9007199254740991-i)) := by
  have hi := inputs ("$rangeCursor170",u64 i) (by simp [copyHeaderEnv])
  simp [copyAnn,copyLoop,snapshot,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,FragmentV1.eval,hi,u64,
    CoreRules.unsigned_sub,
    Bind.bind,Except.bind,Pure.pure,Except.pure]
  exact CoreRules.ofNat64_sub 9007199254740991 i (by decide) (by omega)

theorem copy_prep_exec (i count : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (copyHeaderEnv i count) copyPrep =
      .ok (("j@6629",u64 i)::copyHeaderEnv i count,none) := by
  simp [copyPrep,copyLoop,snapshot,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,
    copyHeaderEnv,keep,u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  rfl

#print axioms copy_checks
#print axioms copy_rank
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
