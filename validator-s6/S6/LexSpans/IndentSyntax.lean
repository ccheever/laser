import S6.LexSpans.Syntax
import S6.LexSpans.FinishJoint

/-!
[observed] Exact projections of the source indentation conditional. The body
is the independently source-checked term, including all nested else-if shapes.
-- @ref LLP 0002.003.001#8-the-s6-pilot — frozen source indentation subtrees.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine

def badBindingSource : Surface.Stmt := .binding true "bad_col" (some (.int .u32)) (.num .u32 1)
def indentConditionSource : Surface.Expr := .binary .eq (.field "s" "depth") (.num .size 0)
def indentStatementSource : Surface.Stmt := loopBody[16]?.getD .continueLoop
def indentYesSource : List Surface.Stmt := match indentStatementSource with | .branch _ yes _ => yes | _ => []
def indentTabSource : Surface.Stmt := indentYesSource[0]?.getD .continueLoop
def indentNoTabSource : Surface.Stmt := match indentTabSource with | .elseIf _ _ next => next | _ => .continueLoop
def indentPushSource : List Surface.Stmt := match indentNoTabSource with | .elseIf _ yes _ => yes | _ => []
def indentPopSource : Surface.Stmt := match indentNoTabSource with | .elseIf _ _ next => next | _ => .continueLoop
def indentPopBodySource : List Surface.Stmt := match indentPopSource with | .branch _ yes _ => yes | _ => []
def topIndexSource : Surface.Expr := .binary .sub (.var "count") (.num .size 1)
def topIndentSource : Surface.Expr := .element "levels" topIndexSource "indent"
def indentPushConditionSource : Surface.Expr := .binary .gt (.var "indent") topIndentSource
def indentPopConditionSource : Surface.Expr := .binary .lt (.var "indent") topIndentSource
def afterSnapshotSource : List Surface.Stmt := [badBindingSource,indentStatementSource] ++ finishSource

theorem indent_statement_source_shape : indentStatementSource = .branch indentConditionSource indentYesSource [] := rfl
theorem indent_tab_source_shape : indentYesSource = [indentTabSource] := rfl
theorem indent_tab_statement_shape : indentTabSource = .elseIf (.var "tab") [.set (.local "refusal") (.num .u32 1)] indentNoTabSource := rfl
theorem indent_push_statement_shape : indentNoTabSource = .elseIf indentPushConditionSource indentPushSource indentPopSource := rfl
theorem indent_pop_statement_shape : indentPopSource = .branch indentPopConditionSource indentPopBodySource [] := rfl
theorem after_snapshot_source_shape : (loopBody.drop 15).take 6 = afterSnapshotSource := rfl

end S6.LexSpans
