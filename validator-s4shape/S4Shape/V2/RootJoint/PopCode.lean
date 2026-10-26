import S4Shape.V2.RootJoint.ChangedStage

-- @ref LLP 0002.003#118-s4-the-route — pin the actual literal pop loop and its scalar/read subtrees.
namespace S4Shape.V2.RootJoint.Indentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

private def findLoop (name : Name) : Stmt → Option Stmt
  | stmt@(.while _ _ ann body) => if ann.name=name then some stmt else findLoop name body
  | .seq first second => (findLoop name first).or (findLoop name second)
  | .ite prep _ yes no => (findLoop name prep).or ((findLoop name yes).or (findLoop name no))
  | _ => none

def loop : Stmt := (findLoop "while@7182" ChangeCode.popBranch).getD .skip
def prep : Stmt := match loop with | .while p _ _ _ => p | _ => .skip
def test : Expr := match loop with | .while _ e _ _ => e | _ => .lit (.bool false)
def ann : LoopAnn := match loop with | .while _ _ a _ => a | _ => Stages.annotation
def body : Stmt := match loop with | .while _ _ _ b => b | _ => .skip

theorem loop_shape : loop = .while prep test ann body := rfl
end S4Shape.V2.RootJoint.Indentation.Pop
