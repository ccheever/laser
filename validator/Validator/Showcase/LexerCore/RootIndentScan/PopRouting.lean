import Validator.Showcase.LexerCore.RootIndentScan.DedentSyntax
import Validator.Showcase.LexerCore.RootIndentScan.FocusRead
import Validator.Showcase.LexerCore.RootIndentScan.ChangedAdmission

/-!
[inferred] Evaluate the frozen short-circuit attribute-only exception using
actual initialized top reads; no attribute truth is assumed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact reinsertion versus dedent branch routing.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
set_option linter.unusedSimpArgs false

def exception (popped indent top : Nat) (flag : Bool) : Prop := popped = 1 ∧ top < indent ∧ flag = true
instance (popped indent top : Nat) (flag : Bool) : Decidable (exception popped indent top flag) := inferInstanceAs (Decidable (popped = 1 ∧ top < indent ∧ flag = true))

def routeProtected : List Name := admitProtected ++ ["bad_col@6782","popped@7117","only_attributes@7150"]
def afterPopEnv (count popped indent : Nat) (flag : Bool) : Env :=
  [("count@5214",u64 count),("popped@7117",u64 popped),("indent@6095",u64 indent),("only_attributes@7150",.bool flag)]

theorem pop_routing_exec (count popped indent top : Nat) (flag : Bool) (rest : List Task)
    (positive : 1 ≤ count) (countBound : count ≤ 5793) (poppedBound : popped ≤ 5793)
    (indent64 : indent < 2^64) (top64 : top < 2^64) :
    ∃ env, focusRun (focusReadRun routeProtected levelLengths (topFetch count top)) levelLengths
      (if exception popped indent top flag then .yes .here else .no .here) afterPop rest
      (afterPopEnv count popped indent flag,()) =
      .ok ((env,()),.stmt (if exception popped indent top flag then reinsertBranch else dedentBranch) :: rest) := by
  have count64 : count < 2^64 := by omega
  have popped64 : popped < 2^64 := by omega
  have subBound : count-1 < 5793 := by omega
  have sub64 : count-1 < 2^64 := by omega
  have sub := ofNat64_sub count 1 count64 positive
  have safe := safe_size_sub count 1 positive (by omega)
  have oneBits : (BitVec.ofNat 64 popped = (1#64)) ↔ popped = 1 := by
    constructor
    · intro h
      have eq := congrArg BitVec.toNat h
      simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt popped64] using eq
    · rintro rfl; rfl
  by_cases one : popped = 1 <;> by_cases larger : top < indent <;> cases flag <;>
    simp (maxSteps := 1000000) [focusRun,focusReadRun,afterPop,popRest,popBranch,popConditional,pushConditional,
      tabConditional,flatConditional,admission,indentationAndSeen,afterSnapshot,lineTail,body,outer,left,right,
      trueArm,falseArm,reinsertBranch,dedentBranch,exception,oneBits,one,larger,
      execWith,readAtom,Symbolic.eval,Symbolic.read,routeProtected,admitProtected,tabProtected,
      afterPopEnv,LaserFragment.fn_935,LaserFragment.stmt_935_0,topFetch,levelLengths,
      Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Value.asBool,Value.asNat,
      unsigned_eq,unsigned_sub,unsigned_gt,unsigned_lt,sub,safe,subBound,u64,
      Nat.mod_eq_of_lt count64,Nat.mod_eq_of_lt popped64,Nat.mod_eq_of_lt sub64,Nat.mod_eq_of_lt top64,
      Nat.mod_eq_of_lt indent64,Bind.bind,Except.bind,Pure.pure,Except.pure] <;> exact ⟨_,rfl⟩

#print axioms pop_routing_exec
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
