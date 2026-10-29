import S6.LexSpans.Syntax
import S6.LexSpans.SuccessJoint
import S6.LexSpans.RestoreSource

/-!
[observed] Exact post-scan source subtrees, including the early refusal break.
-- @ref LLP 0002.003.001#8-the-s6-pilot — frozen source recovery/advance syntax.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine

def recoveryConditionSource : Surface.Expr := .binary .ne (.var "refusal") (.num .u32 0)
def recoveryStatementSource : Surface.Stmt := loopBody[21]?.getD .continueLoop
def refusalBodySource : List Surface.Stmt := match recoveryStatementSource with | .branch _ yes _ => yes | _ => []
def advanceSource : Surface.Stmt := .set (.field "s" "base") (.var "next")
def depthValueSource : Surface.Expr := .conditional (.binary .gt (.field "s" "seen") (.num .size 0))
  (.num .size 0) (.var "saved_depth")
def depthStatementSource : Surface.Stmt := .set (.field "s" "depth") depthValueSource
def refusalIdSource : Surface.Stmt := .set (.element "refs" (.field "s" "nref") "id") (.var "refusal")
def refusalLineSource : Surface.Stmt := .set (.element "refs" (.field "s" "nref") "line") (.field "s" "line")
def refusalColSource : Surface.Stmt := .set (.element "refs" (.field "s" "nref") "col") (.var "bad_col")
def stopStatementSource : Surface.Stmt := .branch (.binary .eq (.field "s" "nref") (.num .size 20))
  [.set (.local "consumed") (.var "next"),.breakLoop] []

theorem recovery_statement_source_shape : recoveryStatementSource = .branch recoveryConditionSource refusalBodySource successSource := rfl

theorem refusal_body_source_shape : refusalBodySource = [
  .set (.local "count") (.var "saved_count"),.forRange "j" (.num .size 0) (.var "count") restoreBodySource,
  depthStatementSource,refusalIdSource,refusalLineSource,refusalColSource,
  .addAssign (.field "s" "nref") (.num .size 1),stopStatementSource] := rfl

theorem post_scan_source_shape : loopBody.drop 21 = [recoveryStatementSource,advanceSource] := rfl

end S6.LexSpans
