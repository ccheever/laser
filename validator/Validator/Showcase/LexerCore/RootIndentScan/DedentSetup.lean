import Validator.Showcase.LexerCore.RootIndentScan.PopRouting
import Validator.Showcase.LexerCore.RootIndentScan.DedentRanges

/-!
[inferred] Checked range initialization and final indentation refusal routing.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve exact reset and recovery continuations after dedents.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
set_option linter.unusedSimpArgs false

def dedentSetupRoute : Focus := .left (.right (.right (.right .here)))
def clearSetupRoute : Focus := .right (.right (.left .here))
def refusalConditional : Stmt := right (right (right clearRange))
def rangeSetupProtected : List Name := routeProtected

def dedentSetupEnv (popped : Nat) : Env :=
  [("$rangeCursor243",u64 0),("j@7633",u64 0),("$rangeEnd242",u64 popped),("$rangeStart241",u64 0),("popped@7117",u64 popped)]
def clearSetupEnv (count : Nat) : Env :=
  [("$rangeCursor250",u64 0),("j@7724",u64 0),("$rangeEnd249",u64 count),("$rangeStart248",u64 0),("count@5214",u64 count)]

theorem dedent_setup_exec (popped : Nat) (rest : List Task) :
    focusRun (focusReadRun rangeSetupProtected levelLengths (fun _ _ _ => .error "no reads")) levelLengths
      dedentSetupRoute dedentBranch rest ([("popped@7117",u64 popped)],()) =
      .ok ((dedentSetupEnv popped,()),.stmt dedentLoop :: .stmt clearRange :: rest) := by
  simp (maxSteps := 1000000) [focusRun,focusReadRun,dedentSetupRoute,dedentBranch,
    afterPop,popRest,popBranch,popConditional,pushConditional,tabConditional,flatConditional,admission,
    indentationAndSeen,afterSnapshot,lineTail,body,outer,left,right,trueArm,falseArm,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,execWith,readAtom,Symbolic.eval,Symbolic.read,
    rangeSetupProtected,routeProtected,admitProtected,tabProtected,dedentSetupEnv,dedentLoop,findIndentLoop,clearRange,
    u64,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem clear_setup_exec (count : Nat) (rest : List Task) :
    focusRun (focusReadRun rangeSetupProtected levelLengths (fun _ _ _ => .error "no reads")) levelLengths
      clearSetupRoute clearRange rest ([("count@5214",u64 count)],()) =
      .ok ((clearSetupEnv count,()),.stmt clearLoop :: .stmt refusalConditional :: rest) := by
  simp (maxSteps := 1000000) [focusRun,focusReadRun,clearSetupRoute,clearRange,dedentBranch,
    afterPop,popRest,popBranch,popConditional,pushConditional,tabConditional,flatConditional,admission,
    indentationAndSeen,afterSnapshot,lineTail,body,outer,left,right,trueArm,falseArm,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,execWith,readAtom,Symbolic.eval,Symbolic.read,
    rangeSetupProtected,routeProtected,admitProtected,tabProtected,clearSetupEnv,clearLoop,findIndentLoop,refusalConditional,
    u64,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

def refusalProtected : List Name := routeProtected.erase "refusal@6753"
def refusalEnv (count indent : Nat) : Env :=
  [("count@5214",u64 count),("indent@6095",u64 indent),("refusal@6753",u32 0)]
def refusalPreparedEnv (count indent top : Nat) : Env :=
  [("$equalityRight258",u64 top),("$loadField257",u64 top),("$index256",u64 (count-1)),
   ("$rhs255",u64 1),("$lhs254",u64 count),("$equalityLeft253",u64 indent)] ++ refusalEnv count indent

def refusalAfterEnv (count indent top : Nat) : Env :=
  if indent = top then refusalPreparedEnv count indent top
  else [("refusal@6753",u32 2),("$assignmentRhs259",u32 2)] ++ refusalPreparedEnv count indent top

theorem refusal_route_exec (count indent top : Nat) (positive : 1 ≤ count) (bound : count ≤ 5793)
    (indent64 : indent < 2^64) (top64 : top < 2^64) :
    execWith (readAtom LaserFragment.fn_935.locals refusalProtected levelLengths (topFetch count top))
      LaserFragment.fn_935.locals refusalProtected levelLengths (refusalEnv count indent) refusalConditional =
      .ok (refusalAfterEnv count indent top,none) := by
  have count64 : count < 2^64 := by omega
  have sub64 : count-1 < 2^64 := by omega
  have subBound : count-1 < 5793 := by omega
  have sub := ofNat64_sub count 1 count64 positive
  have safe := safe_size_sub count 1 positive (by omega)
  have bitsEqual : (BitVec.ofNat 64 indent = BitVec.ofNat 64 top) ↔ indent = top := by
    constructor
    · intro h
      have eq := congrArg BitVec.toNat h
      simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt indent64,Nat.mod_eq_of_lt top64] using eq
    · rintro rfl; rfl
  by_cases equal : indent = top <;>
    simp (maxSteps := 1000000) [refusalConditional,clearRange,dedentBranch,afterPop,popRest,popBranch,popConditional,
      pushConditional,tabConditional,flatConditional,admission,indentationAndSeen,afterSnapshot,lineTail,body,outer,
      left,right,trueArm,falseArm,LaserFragment.fn_935,LaserFragment.stmt_935_0,execWith,readAtom,
      Symbolic.eval,Symbolic.read,refusalProtected,routeProtected,admitProtected,tabProtected,
      refusalEnv,refusalPreparedEnv,refusalAfterEnv,topFetch,levelLengths,Ty.accepts,Width.bits,BEq.beq,
      instBEqWidth.beq,Option.toExcept,Value.asBool,Value.asNat,unsigned_eq,unsigned_sub,unsigned_lt,
      sub,safe,subBound,u64,u32,Nat.mod_eq_of_lt indent64,Nat.mod_eq_of_lt top64,Nat.mod_eq_of_lt sub64,
      bitsEqual,equal,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms dedent_setup_exec
#print axioms clear_setup_exec
#print axioms refusal_route_exec
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
