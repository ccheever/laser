import S4Shape.V2.Root.ProgressLocal
import Validator.Showcase.LexerCore.RootInit.Step

/-!
[observed] These projections select subtrees of the quoted V2 root, never the
optimizer. Each equation is checked against the literal constructor term.
-- @ref LLP 0002.003#118-s4-the-route — replay the particular quoted root against the frozen root.
-/
namespace S4Shape.V2.RootProgress.Literal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit (left right)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def first : Stmt := left shapeRoot.body
def second : Stmt := left (right shapeRoot.body)
def scalars : Stmt := .seq first second
def stores : Stmt := left (right (right shapeRoot.body))
def afterStores : Stmt := right (right (right shapeRoot.body))
def consumed : Stmt := left (left afterStores)
def outer : Stmt := left (right (left afterStores))
def eof : Stmt := right (right (left afterStores))
def returnSetup : Stmt := right afterStores

def prep : Stmt := match outer with | .while p _ _ _ => p | _ => .skip
def condition : Expr := match outer with | .while _ e _ _ => e | _ => .lit (.bool false)
def annotation : LoopAnn := match outer with
  | .while _ _ a _ => a
  | _ => ⟨"unreachable",[],.lit (u64 0),default,[],[],[]⟩
def body : Stmt := match outer with | .while _ _ _ b => b | _ => .skip

def outerRest : List Task := [.stmt eof,.stmt returnSetup]
def headTasks (previous : Option (List Nat)) : List Task :=
  .loopHead prep condition annotation body previous :: outerRest

theorem root_shape : shapeRoot.body = .seq first (.seq second (.seq stores afterStores)) := rfl
theorem after_stores_shape : afterStores = .seq (.seq consumed (.seq outer eof)) returnSetup := rfl
theorem outer_shape : outer = .while prep condition annotation body := rfl
theorem prep_shape : prep = .seq .skip .skip := rfl
theorem condition_shape : condition = .binary .lt .unsigned (.local "s@5117.base") (.local "n@4773") := rfl

def lineTail : Stmt := right body
def afterSnapshot : Stmt := right lineTail
def recovery : Stmt := right (left (right (right afterSnapshot)))
def advance : Stmt := right (right (right afterSnapshot))
def marker (base n : Nat) : List Task :=
  .loopNext prep condition annotation body [n-base] :: outerRest
def recoveryTasks (base n : Nat) : List Task :=
  .stmt recovery :: .stmt advance :: marker base n

theorem after_snapshot_shape : afterSnapshot =
    .seq (left afterSnapshot) (.seq (left (right afterSnapshot))
      (.seq (.seq (left (left (right (right afterSnapshot)))) recovery) advance)) := rfl

def returnCondition : Expr := .binary .eq .unsigned (.local "s@5117.nref") (.lit (u64 0))
def returnSelect : Stmt := .ite (.seq .skip .skip) returnCondition
  (.assign "$ifResult335" (.local "s@5117.ntok"))
  (.assign "$ifResult335" (.lit (u64 0)))
def returnExprs : List Expr := [.local "$ifResult335",.local "s@5117.nref",.local "consumed@5293"]

theorem return_setup_shape : returnSetup =
    .seq (.seq returnSelect .skip) (.seq .skip (.seq .skip (.ret returnExprs))) := rfl

#print axioms root_shape
#print axioms return_setup_shape
end S4Shape.V2.RootProgress.Literal
