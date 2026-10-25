import Validator.Showcase.LexerCore.RootIndentScan.ChangedSyntax
import Validator.Showcase.LexerCore.RootIndentScan.FocusRead

/-!
[inferred] Checked flat non-tab admission to either changing-indentation arm.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized top loads before indentation changes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def admitProtected : List Name := tabProtected ++
  ["s@5117.seen","s@5117.first","s@5117.second","indent@6095","refusal@6753"]
def pushAdmittedEnv (s : LexState) (count indent top finish pos : Nat) : Env :=
  [("$rhs189",u64 top),("$loadField188",u64 top),("$index187",u64 (count-1)),
   ("$rhs186",u64 1),("$lhs185",u64 count),("$lhs184",u64 indent),
   ("$equalityRight182",u64 0),("$equalityLeft181",u64 s.depth),
   ("bad_col@6782",u32 1),("$initializer180",u32 1)] ++ equalEnv s count indent finish pos

def popAdmittedEnv (s : LexState) (count indent top finish pos : Nat) : Env :=
  [("$rhs205",u64 top),("$loadField204",u64 top),("$index203",u64 (count-1)),
   ("$rhs202",u64 1),("$lhs201",u64 count),("$lhs200",u64 indent)] ++
    pushAdmittedEnv s count indent top finish pos

theorem push_admission_exec (s : LexState) (count indent top finish pos : Nat) (rest : List Task)
    (flat : s.depth = 0) (positive : 1 ≤ count) (countBound : count ≤ 5793)
    (indent64 : indent < 2^64) (top64 : top < 2^64) (larger : top < indent) :
    focusRun (focusReadRun admitProtected levelLengths (topFetch count top)) levelLengths pushRoute
      afterSnapshot rest (equalEnv s count indent finish pos,()) =
      .ok ((pushAdmittedEnv s count indent top finish pos,()),.stmt pushBranch :: afterIndentTasks rest) := by
  have count64 : count < 2^64 := by omega
  have subBound : count-1 < 5793 := by omega
  have sub64 : count-1 < 2^64 := by omega
  have sub := ofNat64_sub count 1 count64 positive
  have safe := safe_size_sub count 1 positive (by omega)
  simp (maxSteps := 1000000) [focusRun,focusReadRun,pushRoute,afterSnapshot,indentationAndSeen,
    afterIndentTasks,seenReset,admission,flatConditional,tabConditional,pushConditional,pushBranch,
    trueArm,falseArm,left,right,lineTail,body,outer,LaserFragment.fn_935,LaserFragment.stmt_935_0,
    execWith,readAtom,Symbolic.eval,Symbolic.read,admitProtected,tabProtected,equalEnv,nestedEnv,
    pushAdmittedEnv,LexState.values,flat,topFetch,levelLengths,Ty.accepts,Width.bits,BEq.beq,
    instBEqWidth.beq,Option.toExcept,Value.asBool,Value.asNat,unsigned_eq,unsigned_sub,unsigned_gt,unsigned_lt,
    sub,safe,subBound,u64,u32,Nat.mod_eq_of_lt indent64,Nat.mod_eq_of_lt count64,Nat.mod_eq_of_lt sub64,
    Nat.mod_eq_of_lt top64,larger,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem pop_admission_exec (s : LexState) (count indent top finish pos : Nat) (rest : List Task)
    (flat : s.depth = 0) (positive : 1 ≤ count) (countBound : count ≤ 5793)
    (indent64 : indent < 2^64) (top64 : top < 2^64) (smaller : indent < top) :
    focusRun (focusReadRun admitProtected levelLengths (topFetch count top)) levelLengths popRoute
      afterSnapshot rest (equalEnv s count indent finish pos,()) =
      .ok ((popAdmittedEnv s count indent top finish pos,()),.stmt popBranch :: afterIndentTasks rest) := by
  have count64 : count < 2^64 := by omega
  have subBound : count-1 < 5793 := by omega
  have sub64 : count-1 < 2^64 := by omega
  have sub := ofNat64_sub count 1 count64 positive
  have safe := safe_size_sub count 1 positive (by omega)
  have notLarger : ¬top < indent := by omega
  simp (maxSteps := 1000000) [focusRun,focusReadRun,popRoute,afterSnapshot,indentationAndSeen,
    afterIndentTasks,seenReset,admission,flatConditional,tabConditional,pushConditional,pushBranch,
    popConditional,popBranch,trueArm,falseArm,left,right,lineTail,body,outer,LaserFragment.fn_935,LaserFragment.stmt_935_0,
    execWith,readAtom,Symbolic.eval,Symbolic.read,admitProtected,tabProtected,equalEnv,nestedEnv,
    pushAdmittedEnv,popAdmittedEnv,LexState.values,flat,topFetch,levelLengths,Ty.accepts,Width.bits,BEq.beq,
    instBEqWidth.beq,Option.toExcept,Value.asBool,Value.asNat,unsigned_eq,unsigned_sub,unsigned_gt,unsigned_lt,unsigned_lt,
    sub,safe,subBound,u64,u32,Nat.mod_eq_of_lt indent64,Nat.mod_eq_of_lt count64,Nat.mod_eq_of_lt sub64,
    Nat.mod_eq_of_lt top64,smaller,notLarger,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms push_admission_exec
#print axioms pop_admission_exec
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
