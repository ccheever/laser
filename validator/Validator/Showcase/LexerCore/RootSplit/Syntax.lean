import Validator.Showcase.LexerCore.Contracts

/-!+[observed] Projections below select the frozen root's exact subtrees. The
continuations retain its sequence grouping; no replacement root is defined.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose the pinned constructor tree.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit

def outer : Stmt := match LaserFragment.fn_935.body with
  | .seq _ (.seq _ (.seq _ (.seq (.seq _ (.seq loop _)) _))) => loop
  | _ => .skip
def eof : Stmt := match LaserFragment.fn_935.body with
  | .seq _ (.seq _ (.seq _ (.seq (.seq _ (.seq _ eof)) _))) => eof
  | _ => .skip
def returnSetup : Stmt := match LaserFragment.fn_935.body with
  | .seq _ (.seq _ (.seq _ (.seq _ returned))) => returned
  | _ => .skip
def prep : Stmt := match outer with | .while p _ _ _ => p | _ => .skip
def condition : Expr := match outer with | .while _ e _ _ => e | _ => .lit (.bool false)
def annotation : LoopAnn := match outer with
  | .while _ _ ann _ => ann
  | _ => ⟨"unreachable",[],.lit (u64 0),⟨"",0,0,[]⟩,[],[],[]⟩
def body : Stmt := match outer with | .while _ _ _ b => b | _ => .skip
def lineTail : Stmt := match body with | .seq _ r => r | _ => .skip
def afterSnapshot : Stmt := match lineTail with | .seq _ r => r | _ => .skip
def left (s : Stmt) : Stmt := match s with | .seq l _ => l | _ => .skip
def right (s : Stmt) : Stmt := match s with | .seq _ r => r | _ => .skip
def recovery : Stmt := right (left (right (right afterSnapshot)))
def advance : Stmt := right (right (right afterSnapshot))

def outerRest : List Task := [.stmt eof,.stmt returnSetup]
def headTasks (previous : Option (List Nat)) : List Task :=
  .loopHead prep condition annotation body previous :: outerRest
def marker (base n : Nat) : List Task :=
  .loopNext prep condition annotation body [n-base] :: outerRest
def recoveryTasks (base n : Nat) : List Task :=
  .stmt recovery :: .stmt advance :: marker base n

theorem outer_shape : outer = .while prep condition annotation body := rfl
theorem condition_shape : condition =
    .binary .lt .unsigned (.local "$lhs46") (.local "$rhs47") := rfl
theorem after_snapshot_shape : afterSnapshot =
    .seq (left afterSnapshot) (.seq (left (right afterSnapshot))
      (.seq (.seq (left (left (right (right afterSnapshot)))) recovery) advance)) := rfl

end Validator.Showcase.FragmentV1.Lexer.RootSplit
