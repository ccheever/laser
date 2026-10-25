import Validator.Showcase.LexerCore.Contracts

/-!
[observed] These projections select subtrees of the frozen function; no second
lexer body is defined. The shape equalities are checked by Lean's kernel.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose the frozen constructor tree.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan

def initialization : Stmt := match LaserFragment.fn_934.body with
  | .seq init _ => init
  | _ => .skip

def outer : Stmt := match LaserFragment.fn_934.body with
  | .seq _ (.seq loop _) => loop
  | _ => .skip

def prep : Stmt := match outer with
  | .while prep _ _ _ => prep
  | _ => .skip

def condition : Expr := match outer with
  | .while _ condition _ _ => condition
  | _ => .lit (.bool false)

def annotation : LoopAnn := match outer with
  | .while _ _ ann _ => ann
  | _ => ⟨"unreachable", [], .lit (.bits .w64 0), ⟨"",0,0,[]⟩, [], [], []⟩

def body : Stmt := match outer with
  | .while _ _ _ body => body
  | _ => .skip

theorem body_shape : LaserFragment.fn_934.body =
    .seq initialization (.seq (.while prep condition annotation body) (.ret [.lit (.bits .w32 0)])) := rfl

theorem initialization_shape : initialization =
    .seq (.assign "$initializer0" (.local "start@1300"))
      (.assign "i@1393" (.local "$initializer0")) := rfl

theorem prep_shape : prep =
    .seq (.assign "$lhs1" (.local "i@1393"))
      (.assign "$rhs2" (.local "end@1289")) := rfl

theorem condition_shape : condition =
    .binary .lt .unsigned (.local "$lhs1") (.local "$rhs2") := rfl

end Validator.Showcase.FragmentV1.Lexer.Scan
