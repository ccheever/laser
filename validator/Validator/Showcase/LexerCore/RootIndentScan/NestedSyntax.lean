import Validator.Showcase.LexerCore.RootIndentScan.Tab
import Validator.Showcase.LexerCore.RootIndentScan.ScanTail

/-!
[observed] A positive bracket depth skips indentation, resets classification,
and enters the frozen scan call regardless of the physical line's tab flag.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact nested-line scalar certificates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def scanPreparation : Stmt := match scanConditional with | .ite p _ _ _ => p | _ => .skip
def scanCondition : Expr := match scanConditional with | .ite _ e _ _ => e | _ => .lit (.bool false)
def scanArguments : Stmt := .seq (.assign "$callArgument265" (.local "end@5725"))
  (.assign "$callArgument266" (.local "pos@5780"))
def scanSite : Site := ⟨"lexer.lsr",287,17,[]⟩

theorem scan_conditional_shape : scanConditional = .ite scanPreparation scanCondition
    (.seq scanArguments (scanTail scanSite)) .skip := rfl

def nestedEnv (s : LexState) (count finish pos : Nat) : Env :=
  [("count@5214",u64 count),("end@5725",u64 finish),("pos@5780",u64 pos),("refusal@6753",u32 0)] ++ s.values "s@5117"
def nestedIndentEnv (s : LexState) (count finish pos : Nat) : Env :=
  [("$assignmentRhs261",u32 0),("s@5117.seen",u64 0),("$assignmentRhs260",u64 0),
   ("$equalityRight182",u64 0),("$equalityLeft181",u64 s.depth),
   ("bad_col@6782",u32 1),("$initializer180",u32 1)] ++ nestedEnv s count finish pos

def nestedFlagsEnv (s : LexState) (count finish pos : Nat) : Env :=
  [("s@5117.second",u32 0),("$assignmentRhs262",u32 0),("s@5117.first",u32 0)] ++ nestedIndentEnv s count finish pos

def nestedPrepEnv (s : LexState) (count finish pos : Nat) : Env :=
  [("$equalityRight264",u32 0),("$equalityLeft263",u32 0)] ++ nestedFlagsEnv s count finish pos

def nestedArgsEnv (s : LexState) (count finish pos : Nat) : Env :=
  [("$callArgument266",u64 pos),("$callArgument265",u64 finish)] ++ nestedPrepEnv s count finish pos

 theorem nested_indent_exec (s : LexState) (count finish pos : Nat)
    (positive : 0 < s.depth) (bounded : s.depth < 2^64) :
    Symbolic.exec LaserFragment.fn_935.locals tabProtected Symbolic.noLengths (nestedEnv s count finish pos)
      indentationAndSeen = .ok (nestedIndentEnv s count finish pos,none) := by
  have nonzero : BitVec.ofNat 64 s.depth ≠ BitVec.ofNat 64 0 := by
    intro h
    have := congrArg BitVec.toNat h
    simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt bounded,Nat.zero_mod] at this
    omega
  simp (maxSteps := 1000000) [indentationAndSeen,left,afterSnapshot,lineTail,body,outer,LaserFragment.fn_935,
    LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,tabProtected,Symbolic.noLengths,
    nestedEnv,nestedIndentEnv,LexState.values,u64,u32,evalBinary,Value.asBool,nonzero,
    Ty.accepts,Width.bits,instBEqWidth.beq,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem nested_flags_exec (s : LexState) (count finish pos : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals tabProtected Symbolic.noLengths (nestedIndentEnv s count finish pos)
      classificationReset = .ok (nestedFlagsEnv s count finish pos,none) := by
  simp (maxSteps := 1000000) [classificationReset,left,right,afterSnapshot,lineTail,body,outer,LaserFragment.fn_935,
    LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,tabProtected,
    nestedFlagsEnv,nestedIndentEnv,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,u32,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem nested_prep_exec (s : LexState) (count finish pos : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals tabProtected Symbolic.noLengths (nestedFlagsEnv s count finish pos)
      scanPreparation = .ok (nestedPrepEnv s count finish pos,none) := by
  simp (maxSteps := 1000000) [scanPreparation,scanConditional,left,right,afterSnapshot,lineTail,body,outer,LaserFragment.fn_935,
    LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,tabProtected,
    nestedPrepEnv,nestedFlagsEnv,nestedIndentEnv,nestedEnv,LexState.values,
    Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,u32,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem nested_condition (s : LexState) (count finish pos : Nat) :
    Symbolic.eval (nestedPrepEnv s count finish pos) Symbolic.noLengths scanCondition = .ok (.bool true) := by
  rfl

 theorem nested_arguments_exec (s : LexState) (count finish pos : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals tabProtected Symbolic.noLengths (nestedPrepEnv s count finish pos)
      scanArguments = .ok (nestedArgsEnv s count finish pos,none) := by
  simp [scanArguments,Symbolic.exec,Symbolic.eval,Symbolic.read,tabProtected,nestedArgsEnv,
    nestedPrepEnv,nestedFlagsEnv,nestedIndentEnv,nestedEnv,LaserFragment.fn_935,u64,
    Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms nested_indent_exec
#print axioms nested_condition
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
