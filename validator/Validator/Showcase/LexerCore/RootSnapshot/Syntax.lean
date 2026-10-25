import Validator.Showcase.LexerCore.RootSplit.Contracts

/-! [observed] Exact frozen subtrees for declaration recovery and snapshot copying.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — no replacement root or weakened annotation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot

def snapshot : Stmt := left lineTail
def declaration : Stmt := left (right (left (left snapshot)))
def indentAssign : Stmt := left (left (left snapshot))
def countInit : Stmt := right (right (left (left snapshot)))
def savedScalars : Stmt := right (left snapshot)
def copySetup : Stmt := left (right snapshot)
def cursorSetup : Stmt := left (left (right (right snapshot)))
def copyLoop : Stmt := right (left (right (right snapshot)))
def refusalSetup : Stmt := right (right (right snapshot))
def copyPrep : Stmt := match copyLoop with | .while p _ _ _ => p | _ => .skip
def copyCond : Expr := match copyLoop with | .while _ e _ _ => e | _ => .lit (.bool false)
def copyAnn : LoopAnn := match copyLoop with | .while _ _ ann _ => ann | _ => annotation
def copyBody : Stmt := match copyLoop with | .while _ _ _ b => b | _ => .skip

theorem line_tail_shape : lineTail = .seq snapshot afterSnapshot := rfl
theorem snapshot_shape : snapshot = .seq (.seq (.seq indentAssign (.seq declaration countInit)) savedScalars)
    (.seq copySetup (.seq (.seq cursorSetup copyLoop) refusalSetup)) := rfl
theorem copy_loop_shape : copyLoop = .while copyPrep copyCond copyAnn copyBody := rfl

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
