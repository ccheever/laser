import Validator.Showcase.LexerCore.RootIndentScan.ChangedSyntax
import Validator.Showcase.LexerCore.RootIndentScan.PopLoop

/-!
[observed] Exact continuations following the already proved pop loop.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain the attribute exception, dedent and refusal routing.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan

def afterPop : Stmt := right (right popRest)
def reinsertBranch : Stmt := trueArm afterPop
def dedentBranch : Stmt := falseArm afterPop
def dedentStart : Stmt := left dedentBranch
def clearRange : Stmt := right dedentBranch

def findIndentLoop (name : Name) : Stmt → Option Stmt
  | stmt@(.while _ _ ann body) => if ann.name = name then some stmt else findIndentLoop name body
  | .seq first second => (findIndentLoop name first).or (findIndentLoop name second)
  | .ite prep _ yes no => (findIndentLoop name prep).or ((findIndentLoop name yes).or (findIndentLoop name no))
  | _ => none

def dedentLoop : Stmt := (findIndentLoop "range@7629" dedentBranch).getD .skip
def clearLoop : Stmt := (findIndentLoop "range@7720" dedentBranch).getD .skip

def loopPrep : Stmt → Stmt | .while prep _ _ _ => prep | _ => .skip
def loopCond : Stmt → Expr | .while _ cond _ _ => cond | _ => .lit (.bool false)
def loopAnn : Stmt → LoopAnn | .while _ _ ann _ => ann | _ => RootSplit.annotation
def loopBody : Stmt → Stmt | .while _ _ _ body => body | _ => .skip

def popSetupRoute : Focus := .right (.right (.left .here))

def popSetupEnv (count saved indent : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("only_attributes@7150",.bool false),("$initializer207",.bool false),
   ("popped@7117",u64 0),("$initializer206",u64 0),
   ("count@5214",u64 count),("saved_count@6571",u64 saved),("indent@6095",u64 indent)]

theorem pop_after_shape : popBranch = .seq popStart (.seq
    (.assign "only_attributes@7150" (.local "$initializer207")) (.seq popLoop afterPop)) := rfl

end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
