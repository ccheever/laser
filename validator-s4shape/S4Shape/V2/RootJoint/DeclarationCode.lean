import S4Shape.V2.RootJoint.SnapshotFront

-- @ref LLP 0002.003#118-s4-the-route — exact declaration, newline-choice and manual-token subtrees of the literal root.
namespace S4Shape.V2.RootJoint.SnapshotCopy.Declaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open RootSplit RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def prep : Stmt := match declaration with | .ite p _ _ _ => p | _ => .skip
def cond : Expr := match declaration with | .ite _ e _ _ => e | _ => .lit (.bool false)
def yes : Stmt := match declaration with | .ite _ _ y _ => y | _ => .skip
def depthSetup : Stmt := left yes
def depthAssign : Stmt := left (right yes)
def newlineChoice : Stmt := right (right yes)
def choicePrep : Stmt := match newlineChoice with | .ite p _ _ _ => p | _ => .skip
def choiceCond : Expr := match newlineChoice with | .ite _ e _ _ => e | _ => .lit (.bool false)
def manual : Stmt := match newlineChoice with | .ite _ _ y _ => y | _ => .skip
def fallback : Stmt := match newlineChoice with | .ite _ _ _ n => n | _ => .skip

theorem decl_shape : declaration = .ite prep cond yes .skip := rfl
theorem yes_shape : yes = .seq depthSetup (.seq depthAssign newlineChoice) := rfl
theorem choice_shape : newlineChoice = .ite choicePrep choiceCond manual fallback := rfl

end S4Shape.V2.RootJoint.SnapshotCopy.Declaration
