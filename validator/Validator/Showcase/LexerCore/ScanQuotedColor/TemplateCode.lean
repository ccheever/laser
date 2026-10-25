import Validator.Showcase.LexerCore.ScanQuotedColor.ReadJoin

/-!
[inferred] Scalar setup and result inspection around the frozen template call.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked Option routing without an unwrap assumption.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def templateBefore : Stmt := left (left templateArm)
def templateArg : Stmt := left (left (right (left templateArm)))
def templateCall : Stmt := right (left (right (left templateArm)))
def templateCopies : Stmt := right (right (left templateArm))
def templatePost : Stmt := right templateArm

theorem template_arm_shape : templateArm =
    .seq (.seq templateBefore (.seq (.seq templateArg templateStatement) templateCopies)) templatePost := rfl

def templateInput (ntok pos finish : Nat) : Symbolic.Env :=
  [("s@1319.ntok",u64 ntok),
   ("i@1393",u64 pos),
   ("end@1289",u64 finish)]

def templateBeforeEnv (ntok pos finish : Nat) : Symbolic.Env :=
  [("$callArgument259",u64 finish),
   ("$callArgument258",u64 pos),
   ("scratch_start@3421",u64 ntok),
   ("$initializer257",u64 ntok),
   ("s@1319.ntok",u64 ntok),
   ("i@1393",u64 pos),
   ("end@1289",u64 finish)]

def templateArgEnv (ntok pos finish : Nat) : Symbolic.Env :=
  [("$callArgument260",u64 ntok),
   ("$callArgument259",u64 finish),
   ("$callArgument258",u64 pos),
   ("scratch_start@3421",u64 ntok),
   ("$initializer257",u64 ntok),
   ("s@1319.ntok",u64 ntok),
   ("i@1393",u64 pos),
   ("end@1289",u64 finish)]

def templateResultEnv (tag : Bool) (payload pos finish : Nat) : Symbolic.Env :=
  [("$callResult261",.bool tag),
   ("$callResult262",u64 payload),
   ("i@1393",u64 pos),
   ("end@1289",u64 finish)]

def templateCopiesEnv (tag : Bool) (payload pos finish : Nat) : Symbolic.Env :=
  [("template@3454.tag",.bool tag),
   ("$initializer264",u64 payload),
   ("$initializer263",.bool tag),
   ("$callResult261",.bool tag),
   ("$callResult262",u64 payload),
   ("i@1393",u64 pos),
   ("end@1289",u64 finish)]

def templatePostFalseEnv (tag : Bool) (payload pos finish : Nat) : Symbolic.Env :=
  [("$receiver266",u64 payload),
   ("$receiver265",.bool tag),
   ("template@3454.payload",u64 payload),
   ("template@3454.tag",.bool tag),
   ("$initializer264",u64 payload),
   ("$initializer263",.bool tag),
   ("$callResult261",.bool tag),
   ("$callResult262",u64 payload),
   ("i@1393",u64 pos),
   ("end@1289",u64 finish)]

def templatePostTrueEnv (tag : Bool) (payload pos finish : Nat) : Symbolic.Env :=
  [("kind@1773",u32 4),
   ("$assignmentRhs270",u32 4),
   ("i@1393",u64 payload),
   ("$assignmentRhs269",u64 payload),
   ("$receiver268",u64 payload),
   ("$receiver267",.bool tag),
   ("$receiver266",u64 payload),
   ("$receiver265",.bool tag),
   ("template@3454.payload",u64 payload),
   ("template@3454.tag",.bool tag),
   ("$initializer264",u64 payload),
   ("$initializer263",.bool tag),
   ("$callResult261",.bool tag),
   ("$callResult262",u64 payload),
   ("i@1393",u64 pos),
   ("end@1289",u64 finish)]


def templatePostEnv (tag : Bool) (payload pos finish : Nat) : Symbolic.Env :=
  if tag then templatePostTrueEnv tag payload pos finish else templatePostFalseEnv tag payload pos finish

theorem template_before_run :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a) fetch)
      LaserFragment.fn_934.locals quoteKeep (sourceLengths a) (templateInput ntok pos finish) templateBefore =
      .ok (templateBeforeEnv ntok pos finish,.normal) := rfl

theorem template_arg_run :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a) fetch)
      LaserFragment.fn_934.locals quoteKeep (sourceLengths a) (templateBeforeEnv ntok pos finish) templateArg =
      .ok (templateArgEnv ntok pos finish,.normal) := rfl

theorem template_copies_run :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a) fetch)
      LaserFragment.fn_934.locals quoteKeep (sourceLengths a) (templateResultEnv tag payload pos finish) templateCopies =
      .ok (templateCopiesEnv tag payload pos finish,.normal) := rfl

theorem template_post_run (tag : Bool) :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a) fetch)
      LaserFragment.fn_934.locals quoteKeep (sourceLengths a) (templateCopiesEnv tag payload pos finish) templatePost =
      .ok (templatePostEnv tag payload pos finish,if tag then .normal else .returned [u32 6]) := by cases tag <;> rfl

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
