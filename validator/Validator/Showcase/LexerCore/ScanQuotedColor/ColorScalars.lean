import Validator.Showcase.LexerCore.ScanQuotedColor.ColorLoop
import Validator.Showcase.LexerCore.ScanQuotedColor.AtColor

/-!
[inferred] Scalar setup and guarded count capture surrounding the color loop.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — safe color count arithmetic.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def colorInit : Stmt := left (left colorArm)
def colorCapture : Stmt := right (left (right (left colorArm)))
def colorGuard : Stmt := right (right (left colorArm))
theorem color_arm_shape : colorArm =
    .seq (.seq colorInit (.seq (.seq colorLoop colorCapture) colorGuard)) (right colorArm) := rfl

def colorInitEnv (pos finish : Nat) : Symbolic.Env :=
  [("i@1393",u64 (pos+1)),("$assignmentRhs274",u64 1),("$compoundPlace273",u64 pos),
    ("i@1393",u64 pos),("end@1289",u64 finish)]

theorem color_init_run (bound : pos+1 ≤ 9007199254740991) :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a) fetch)
      LaserFragment.fn_934.locals quoteKeep (sourceLengths a) (colorEnv pos finish) colorInit =
        .ok (colorInitEnv pos finish,.normal) := by
  apply Symbolic.cert_seq
  · apply Symbolic.cert_seq
    · exact Symbolic.cert_assign rfl rfl (by decide) rfl
    · exact Symbolic.cert_assign rfl rfl (by decide) rfl
  · apply Symbolic.cert_seq
    · apply Symbolic.cert_guard
      exact safe_expr (by rfl) (by rfl) (safe_size_add pos 1 bound)
    · apply Symbolic.cert_assign (value := u64 (pos+1))
      · exact binary_expr (by rfl) (by rfl) (add_eval pos 1)
      · rfl
      · decide
      · rfl

def colorCaptureInput (begin next finish : Nat) : Symbolic.Env :=
  [("i@1393",u64 next),("begin@1610",u64 begin),("end@1289",u64 finish)]
def colorCaptureEnv (begin next finish : Nat) : Symbolic.Env :=
  ("$lhs307",u64 next)::colorCaptureInput begin next finish
def colorGuardEnv (begin next finish : Nat) : Symbolic.Env :=
  ("$rhs308",u64 begin)::colorCaptureEnv begin next finish

theorem color_capture_run :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a) fetch)
      LaserFragment.fn_934.locals quoteKeep (sourceLengths a) (colorCaptureInput begin next finish) colorCapture =
        .ok (colorCaptureEnv begin next finish,.normal) := by rfl

theorem color_guard_run (ordered : begin ≤ next) (small : next ≤ 9007199254740991) :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a) fetch)
      LaserFragment.fn_934.locals quoteKeep (sourceLengths a) (colorCaptureEnv begin next finish) colorGuard =
        .ok (colorGuardEnv begin next finish,.normal) := by
  apply Symbolic.cert_seq
  · exact Symbolic.cert_assign rfl rfl (by decide) rfl
  · apply Symbolic.cert_guard
    exact safe_expr (by rfl) (by rfl) (safe_size_sub next begin ordered small)

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
