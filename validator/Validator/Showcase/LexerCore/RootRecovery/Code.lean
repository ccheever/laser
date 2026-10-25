import Validator.Showcase.LexerCore.RootSplit.Contracts

/-!
[observed] Every statement below projects the frozen recovery branch; the
original sequence grouping is retained by the shape equalities.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — frozen recovery control tree.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare

def preparation : Stmt := match recovery with | .ite p _ _ _ => p | _ => .skip
def test : Expr := match recovery with | .ite _ e _ _ => e | _ => .lit (.bool false)
def refused : Stmt := match recovery with | .ite _ _ yes _ => yes | _ => .skip
def restoreSetup : Stmt := left (left refused)
def restore : Stmt := right (right restoreSetup)
def restoreLead : Stmt := left restoreSetup
def restoreRange : Stmt := left (right restoreSetup)
def restoreCursor : Stmt := left (right (right restoreSetup))
def copyLoop : Stmt := right (right (right restoreSetup))
def copyPrep : Stmt := match copyLoop with | .while p _ _ _ => p | _ => .skip
def copyTest : Expr := match copyLoop with | .while _ e _ _ => e | _ => .lit (.bool false)
def copyAnn : LoopAnn := match copyLoop with | .while _ _ ann _ => ann | _ => annotation
def copyBody : Stmt := match copyLoop with | .while _ _ _ b => b | _ => .skip
def copyIndent : Stmt := left copyBody
def copyAttributes : Stmt := left (right copyBody)
def copyLast : Stmt := right (right copyBody)
def depthAndId : Stmt := right (left refused)
def otherFields : Stmt := right refused

theorem recovery_shape : recovery = .ite preparation test refused
    (match recovery with | .ite _ _ _ no => no | _ => .skip) := rfl

theorem refused_shape : refused = .seq (.seq restoreSetup depthAndId) otherFields := rfl
-- The exact range setup is separately checked before admitting its loop.
theorem restore_shape : restoreSetup = .seq restoreLead
    (.seq restoreRange (.seq restoreCursor copyLoop)) := rfl

theorem loop_shape : copyLoop = .while copyPrep copyTest copyAnn copyBody := rfl

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
