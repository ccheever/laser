import Validator.Showcase.LexerCore.ScanSplit.Contracts
import Validator.Showcase.LexerCore.Proofs

/-!
[observed] These projections select the frozen quoted, template and color subtrees.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve exact statement grouping.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Scan

def yes (s : Stmt) : Stmt := match s with | .ite _ _ t _ => t | _ => .skip
def no (s : Stmt) : Stmt := match s with | .ite _ _ _ f => f | _ => .skip
def testPrep (s : Stmt) : Stmt := match s with | .ite p _ _ _ => p | _ => .skip
def testExpr (s : Stmt) : Expr := match s with | .ite _ e _ _ => e | _ => .lit (.bool false)
def left (s : Stmt) : Stmt := match s with | .seq l _ => l | _ => .skip
def right (s : Stmt) : Stmt := match s with | .seq _ r => r | _ => .skip

def decimalChoice : Stmt := no route
def quoteChoice : Stmt := no decimalChoice
def templateChoice : Stmt := no quoteChoice
def colorChoice : Stmt := no templateChoice
def quoteArm : Stmt := yes quoteChoice
def templateArm : Stmt := yes templateChoice
def colorArm : Stmt := yes colorChoice

def quoteInitialization : Stmt := left quoteArm
def quoteLoop : Stmt := right (left (right quoteArm))
def quoteAfterLoop : Stmt := right (right quoteArm)
def quotePrep : Stmt := match quoteLoop with | .while p _ _ _ => p | _ => .skip
def quoteCondition : Expr := match quoteLoop with | .while _ e _ _ => e | _ => .lit (.bool false)
def quoteAnnotation : LoopAnn := match quoteLoop with
  | .while _ _ ann _ => ann
  | _ => ⟨"unreachable",[],.lit (u64 0),⟨"",0,0,[]⟩,[],[],[]⟩
def quoteBody : Stmt := match quoteLoop with | .while _ _ _ b => b | _ => .skip

theorem quote_arm_shape : quoteArm = .seq quoteInitialization
    (.seq (.seq (left (left (right quoteArm))) quoteLoop) quoteAfterLoop) := rfl
 theorem quote_loop_shape : quoteLoop = .while quotePrep quoteCondition quoteAnnotation quoteBody := rfl
 theorem route_shape : route = .ite (testPrep route) (testExpr route) (yes route) decimalChoice := rfl
 theorem decimal_shape : decimalChoice = .ite (testPrep decimalChoice) (testExpr decimalChoice) (yes decimalChoice) quoteChoice := rfl
 theorem quote_shape : quoteChoice = .ite (testPrep quoteChoice) (testExpr quoteChoice) quoteArm templateChoice := rfl
 theorem template_shape : templateChoice = .ite (testPrep templateChoice) (testExpr templateChoice) templateArm colorChoice := rfl
 theorem color_shape : colorChoice = .ite (testPrep colorChoice) (testExpr colorChoice) colorArm (no colorChoice) := rfl

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
