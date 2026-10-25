import Validator.Showcase.LexerCore.RootIndentScan.ChangedSyntax
import Validator.Showcase.LexerCore.RootIndentScan.TabStep
import Validator.Showcase.LexerCore.RootIndentScan.FocusRead

/-!
[inferred] Shared reset and scan routing after every indentation branch.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — resets precede the real scan-or-refusal continuation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option Elab.async false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

def finishProtected : List Name := tabProtected ++ ["indent@6095","bad_col@6782"]
def finishEnv (s : LexState) (count finish pos code : Nat) : Env :=
  [("count@5214",u64 count),("end@5725",u64 finish),("pos@5780",u64 pos),
   ("refusal@6753",u32 code),("bad_col@6782",u32 1)] ++ s.values "s@5117"
def seenResetEnv (s : LexState) (count finish pos code : Nat) : Env :=
  [("$assignmentRhs261",u32 0),("s@5117.seen",u64 0),("$assignmentRhs260",u64 0)] ++ finishEnv s count finish pos code

def finishFlagsEnv (s : LexState) (count finish pos code : Nat) : Env :=
  [("s@5117.second",u32 0),("$assignmentRhs262",u32 0),("s@5117.first",u32 0)] ++ seenResetEnv s count finish pos code

def finishPrepEnv (s : LexState) (count finish pos code : Nat) : Env :=
  [("$equalityRight264",u32 0),("$equalityLeft263",u32 code)] ++ finishFlagsEnv s count finish pos code

def finishArgsEnv (s : LexState) (count finish pos : Nat) : Env :=
  [("$callArgument266",u64 pos),("$callArgument265",u64 finish)] ++ finishPrepEnv s count finish pos 0

def finishScanRoute : Focus := .right (.left (.left (.yes (.right .here))))
def finishSkipRoute : Focus := .right (.left (.left (.no .here)))

theorem seen_reset_exec (s : LexState) (count finish pos code : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals finishProtected Symbolic.noLengths (finishEnv s count finish pos code)
      seenReset = .ok (seenResetEnv s count finish pos code,none) := by
  simp [seenReset,indentationAndSeen,afterSnapshot,lineTail,body,outer,left,right,LaserFragment.fn_935,
    LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,finishProtected,tabProtected,
    finishEnv,seenResetEnv,u64,u32,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

private theorem finish_focus_exec (s : LexState) (count finish pos code : Nat) (rest : List Task)
    (clean : code = 0 ∨ code = 2) :
    focusRun (focusReadRun finishProtected levelLengths (fun _ _ _ => .error "no reads")) levelLengths
      (if code = 0 then finishScanRoute else finishSkipRoute) (right afterSnapshot) rest
      (seenResetEnv s count finish pos code,()) =
      .ok (((if code = 0 then finishArgsEnv s count finish pos else finishPrepEnv s count finish pos code),()),
        .stmt (if code = 0 then scanTail scanSite else .skip) :: .stmt recovery :: .stmt RootSplit.advance :: rest) := by
  rcases clean with rfl | rfl <;>
    simp (maxSteps := 1000000) [focusRun,focusReadRun,finishScanRoute,finishSkipRoute,afterSnapshot,
      lineTail,body,outer,left,right,LaserFragment.fn_935,LaserFragment.stmt_935_0,
      execWith,readAtom,Symbolic.eval,Symbolic.read,finishProtected,tabProtected,
      seenResetEnv,finishFlagsEnv,finishPrepEnv,finishArgsEnv,finishEnv,scanTail,refusalCopy,
      scanStatement,scanSite,LexState.names,recovery,RootSplit.advance,u64,u32,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,
      evalBinary,Value.asBool,instBEqBinOp.beq,BinOp.ctorIdx,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem finish_scan_exec (s : LexState) (count finish pos : Nat) (rest : List Task) :
    focusRun (focusReadRun finishProtected levelLengths (fun _ _ _ => .error "no reads")) levelLengths
      finishScanRoute (right afterSnapshot) rest (seenResetEnv s count finish pos 0,()) =
      .ok ((finishArgsEnv s count finish pos,()),.stmt (scanTail scanSite) :: .stmt recovery :: .stmt RootSplit.advance :: rest) := by
  simpa only [↓reduceIte] using finish_focus_exec s count finish pos 0 rest (Or.inl rfl)

theorem finish_skip_exec (s : LexState) (count finish pos : Nat) (rest : List Task) :
    focusRun (focusReadRun finishProtected levelLengths (fun _ _ _ => .error "no reads")) levelLengths
      finishSkipRoute (right afterSnapshot) rest (seenResetEnv s count finish pos 2,()) =
      .ok ((finishPrepEnv s count finish pos 2,()),.stmt .skip :: .stmt recovery :: .stmt RootSplit.advance :: rest) := by
  simpa only [show (2:Nat) ≠ 0 by decide,↓reduceIte] using finish_focus_exec s count finish pos 2 rest (Or.inr rfl)

#print axioms seen_reset_exec
#print axioms finish_scan_exec
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
