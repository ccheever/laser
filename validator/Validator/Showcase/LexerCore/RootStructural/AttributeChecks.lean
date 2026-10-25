import Validator.Showcase.LexerCore.RootStructural.Execution

/-! [inferred] Check the actual attribute-loop invariant, test and rank.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — annotations remain executed proof obligations.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def headerEnv (i count : Nat) : Env :=
  [("$rangeCursor306",u64 i),("$rangeStart304",u64 0),("$rangeEnd305",u64 count)]

theorem keep_params : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ keep := by
  simp [LaserFragment.fn_935,paramNames,keep]

theorem attr_checks (c : Config) (i count : Nat) (bound : i ≤ count) (cap : count ≤ 5793)
    (inputs : Inputs c (headerEnv i count)) :
    checkClauses c.frame c.state attrAnn.invariants = .ok none := by
  have hi := inputs ("$rangeCursor306",u64 i) (by simp [headerEnv])
  have hz := inputs ("$rangeStart304",u64 0) (by simp [headerEnv])
  simp [attrAnn,attrLoop,attrYes,attributes,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,checkClauses,evalBool,FragmentV1.eval,hi,hz,u64,
    CoreRules.unsigned_ge,Value.asBool,Width.bits,BitVec.toNat_ofNat,
    Bind.bind,Except.bind,Pure.pure,Except.pure,Nat.mod_eq_of_lt (show i < 2^64 by omega)]

theorem attr_test (c : Config) (i count : Nat) (bound : i ≤ count) (cap : count ≤ 5793)
    (inputs : Inputs c (headerEnv i count)) :
    evalBool c.frame c.state attrLoopCond = .ok (decide (i < count)) := by
  have hi := inputs ("$rangeCursor306",u64 i) (by simp [headerEnv])
  have hn := inputs ("$rangeEnd305",u64 count) (by simp [headerEnv])
  simp [attrLoopCond,attrLoop,attrYes,attributes,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,evalBool,FragmentV1.eval,hi,hn,u64,
    CoreRules.unsigned_lt,Value.asBool,Width.bits,BitVec.toNat_ofNat,
    Bind.bind,Except.bind,Pure.pure,Except.pure,Nat.mod_eq_of_lt (show i < 2^64 by omega),
    Nat.mod_eq_of_lt (show count < 2^64 by omega)]

theorem attr_rank (c : Config) (i count : Nat) (bound : i ≤ count) (cap : count ≤ 5793)
    (inputs : Inputs c (headerEnv i count)) :
    FragmentV1.eval c.frame c.state attrAnn.rank = .ok (u64 (9007199254740991-i)) := by
  have hi := inputs ("$rangeCursor306",u64 i) (by simp [headerEnv])
  simp [attrAnn,attrLoop,attrYes,attributes,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,FragmentV1.eval,hi,u64,
    CoreRules.unsigned_sub,
    Bind.bind,Except.bind,Pure.pure,Except.pure]
  exact CoreRules.ofNat64_sub 9007199254740991 i (by decide) (by omega)

theorem attr_prep_exec (i count : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (headerEnv i count) attrLoopPrep =
      .ok (("j@8550",u64 i)::headerEnv i count,none) := by
  simp [attrLoopPrep,attrLoop,attrYes,attributes,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,
    headerEnv,keep,u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  rfl

#print axioms attr_checks
#print axioms attr_rank
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
