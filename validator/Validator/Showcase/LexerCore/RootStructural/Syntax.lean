import Validator.Showcase.LexerCore.RootSplit.Contracts

/-! [observed] Exact frozen subtrees for the root success branch.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose the original constructor grouping.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural

def success : Stmt := match recovery with | .ite _ _ _ s => s | _ => .skip
def testPrep : Stmt := match recovery with | .ite p _ _ _ => p | _ => .skip
def test : Expr := match recovery with | .ite _ e _ _ => e | _ => .lit (.bool true)
def failure : Stmt := match recovery with | .ite _ _ s _ => s | _ => .skip
def attributes : Stmt := left success
def newline : Stmt := right success
def attrPrep : Stmt := match attributes with | .ite p _ _ _ => p | _ => .skip
def attrCond : Expr := match attributes with | .ite _ e _ _ => e | _ => .lit (.bool false)
def attrYes : Stmt := match attributes with | .ite _ _ s _ => s | _ => .skip
def attrLoop : Stmt := right (right (right attrYes))
def attrSetup : Stmt := .seq (left attrYes) (.seq (left (right attrYes)) (left (right (right attrYes))))
def attrLoopPrep : Stmt := match attrLoop with | .while p _ _ _ => p | _ => .skip
def attrLoopCond : Expr := match attrLoop with | .while _ e _ _ => e | _ => .lit (.bool false)
def attrAnn : LoopAnn := match attrLoop with | .while _ _ ann _ => ann | _ => annotation
def attrBody : Stmt := match attrLoop with | .while _ _ _ b => b | _ => .skip
def newlinePrep : Stmt := match newline with | .ite p _ _ _ => p | _ => .skip
def newlineCond : Expr := match newline with | .ite _ e _ _ => e | _ => .lit (.bool false)
def newlineYes : Stmt := match newline with | .ite _ _ s _ => s | _ => .skip

theorem recovery_shape : recovery = .ite testPrep test failure success := rfl
theorem success_shape : success = .seq attributes newline := rfl
theorem attributes_shape : attributes = .ite attrPrep attrCond attrYes .skip := rfl
theorem attrYes_shape : attrYes = .seq (left attrYes) (.seq (left (right attrYes)) (.seq (left (right (right attrYes))) attrLoop)) := rfl
theorem attrLoop_shape : attrLoop = .while attrLoopPrep attrLoopCond attrAnn attrBody := rfl
theorem newline_shape : newline = .ite newlinePrep newlineCond newlineYes .skip := rfl
theorem advance_shape : advance = .seq (.assign "$assignmentRhs319" (.local "next@5638"))
    (.assign "s@5117.base" (.local "$assignmentRhs319")) := rfl

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
