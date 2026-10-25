import Validator.Showcase.LexerCore.RootIndentScan.Syntax
import Validator.Showcase.LexerCore.RootIndentScan.Ledger
import Validator.Showcase.LexerCore.Rules.EnvFacts
import Validator.Showcase.LexerCore.StateBundleReads
import Validator.Showcase.LexerCore.StateFacts

/-!
[inferred] The tab-refusal arm executes no helper and changes no memory.
Its reset and skipped scan conditional still follow the frozen IR exactly.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — refusal one retains the saved depth and token count.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000

def tabProtected : List Name :=
  ["n@4773","tok_cap@4807","pos@5780","end@5725","next@5638","tab@5805",
   "consumed@5293","count@5214","saved_count@6571","saved_depth@6599",
   "s@5117.ntok","s@5117.nref","s@5117.depth","s@5117.line","s@5117.base"]

def tabEnv (s : LexState) (count indent : Nat) : Env :=
  [("tab@5805",.bool true),("count@5214",u64 count),("indent@6095",u64 indent),
   ("refusal@6753",u32 0)] ++ s.values "s@5117"

def tabIndentEnv (s : LexState) (count indent : Nat) : Env :=
  [("$assignmentRhs261",u32 0),("s@5117.seen",u64 0),("$assignmentRhs260",u64 0),
   ("refusal@6753",u32 1),("$assignmentRhs183",u32 1),
   ("$equalityRight182",u64 0),("$equalityLeft181",u64 s.depth),
   ("bad_col@6782",u32 1),("$initializer180",u32 1)] ++ tabEnv s count indent

def tabFlagsEnv (s : LexState) (count indent : Nat) : Env :=
  [("s@5117.second",u32 0),("$assignmentRhs262",u32 0),("s@5117.first",u32 0)] ++
    tabIndentEnv s count indent

def tabScannedEnv (s : LexState) (count indent : Nat) : Env :=
  [("$equalityRight264",u32 0),("$equalityLeft263",u32 1)] ++ tabFlagsEnv s count indent

 theorem tab_indent_exec (s : LexState) (count indent : Nat) (flat : s.depth = 0) :
    Symbolic.exec LaserFragment.fn_935.locals tabProtected Symbolic.noLengths (tabEnv s count indent)
      indentationAndSeen = .ok (tabIndentEnv s count indent,none) := by
  simp (maxSteps := 1000000) [indentationAndSeen,left,afterSnapshot,lineTail,body,outer,LaserFragment.fn_935,
    LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,tabProtected,Symbolic.noLengths,
    tabEnv,tabIndentEnv,LexState.values,flat,u64,u32,evalBinary,Value.asBool,
    Ty.accepts,Width.bits,instBEqWidth.beq,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem tab_flags_exec (s : LexState) (count indent : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals tabProtected Symbolic.noLengths (tabIndentEnv s count indent)
      classificationReset = .ok (tabFlagsEnv s count indent,none) := by
  simp (maxSteps := 1000000) [classificationReset,left,right,afterSnapshot,lineTail,body,outer,LaserFragment.fn_935,
    LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,tabProtected,
    tabFlagsEnv,tabIndentEnv,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,u32,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem tab_scan_exec (s : LexState) (count indent : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals tabProtected Symbolic.noLengths (tabFlagsEnv s count indent)
      scanConditional = .ok (tabScannedEnv s count indent,none) := by
  simp (maxSteps := 1000000) [scanConditional,left,right,afterSnapshot,lineTail,body,outer,LaserFragment.fn_935,
    LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,tabProtected,
    tabScannedEnv,tabFlagsEnv,tabIndentEnv,Ty.accepts,Width.bits,instBEqWidth.beq,u32,evalBinary,Value.asBool,
    BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms tab_indent_exec
#print axioms tab_flags_exec
#print axioms tab_scan_exec
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
