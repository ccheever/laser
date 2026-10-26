import S4Shape.V2.RootJoint.VariantFocusRead
import S4Shape.V2.RootJoint.TopRead
import Validator.Showcase.LexerCore.RootIndentScan.AdmissionReady

-- @ref LLP 0002.003#118-s4-the-route — preserve the literal changing-indentation subtrees without evaluating cleanup construction.
namespace S4Shape.V2.RootJoint.Indentation.ChangeCode
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def admission : Stmt := left indentation
def badInit : Stmt := left (right admission)
def flat : Stmt := right (right admission)
def tab : Stmt := trueArm flat
def tabRefused : Stmt := trueArm tab
def push : Stmt := falseArm tab
def pushBranch : Stmt := trueArm push
def pop : Stmt := falseArm push
def popBranch : Stmt := trueArm pop
def flatPrep : Stmt := match flat with | .ite p _ _ _ => p | _ => .skip
def flatCond : Expr := match flat with | .ite _ e _ _ => e | _ => .lit (.bool false)
def tabPrep : Stmt := match tab with | .ite p _ _ _ => p | _ => .skip
def tabCond : Expr := match tab with | .ite _ e _ _ => e | _ => .lit (.bool false)
def pushPrep : Stmt := match push with | .ite p _ _ _ => p | _ => .skip
def pushCond : Expr := match push with | .ite _ e _ _ => e | _ => .lit (.bool false)
def popPrep : Stmt := match pop with | .ite p _ _ _ => p | _ => .skip
def popCond : Expr := match pop with | .ite _ e _ _ => e | _ => .lit (.bool false)
def seenReset : Stmt := right indentation
def tail : Stmt := right Stages.afterSnapshot
def afterIndentTasks (rest : List Task) : List Task := .stmt seenReset :: .stmt tail :: rest

theorem full_shape : Stages.afterSnapshot = .seq (.seq admission seenReset) tail := rfl
theorem admission_shape : admission = .seq .skip (.seq badInit flat) := rfl
theorem bad_shape : badInit = .assign "bad_col@6782" (.lit (u32 1)) := rfl
theorem flat_shape : flat = .ite flatPrep flatCond tab .skip := rfl
theorem tab_shape : tab = .ite tabPrep tabCond tabRefused push := rfl
theorem push_shape : push = .ite pushPrep pushCond pushBranch pop := rfl
theorem pop_shape : pop = .ite popPrep popCond popBranch .skip := rfl
theorem flat_prep : flatPrep = .seq .skip .skip := rfl
theorem flat_cond : flatCond = .binary .eq .unsigned (.local "s@5117.depth") (.lit (u64 0)) := rfl
theorem tab_prep : tabPrep = .skip := rfl
theorem tab_cond : tabCond = .local "tab@5805" := rfl
theorem push_cond : pushCond = .binary .gt .unsigned (.local "indent@6095") (.local "$loadField188") := rfl
theorem pop_cond : popCond = .binary .lt .unsigned (.local "indent@6095") (.local "$loadField204") := rfl
end S4Shape.V2.RootJoint.Indentation.ChangeCode
