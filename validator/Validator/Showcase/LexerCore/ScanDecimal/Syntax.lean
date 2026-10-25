import Validator.Showcase.LexerCore.ScanSplit.Contracts

/-!
[observed] These are projections of the frozen decimal arm, including its three
loops; no replacement program is introduced.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact decimal constructor subtrees.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal

def left : Stmt → Stmt | .seq x _ => x | _ => .skip
def right : Stmt → Stmt | .seq _ x => x | _ => .skip
def yes : Stmt → Stmt | .ite _ _ x _ => x | _ => .skip
def setup : Stmt → Stmt | .ite x _ _ _ => x | _ => .skip
def test : Stmt → Expr | .ite _ x _ _ => x | _ => .lit (.bool false)

def arm : Stmt := yes LaserFragment.stmt_934_0

def whole : Stmt := left (left (left arm))
def fraction : Stmt := right (left (left arm))
def exponentInit : Stmt := right (left arm)
def exponent : Stmt := left (left (right arm))
def overflow : Stmt := right (left (right arm))
def kind : Stmt := right (right arm)

theorem arm_shape : arm = .seq (.seq (.seq whole fraction) exponentInit)
    (.seq (.seq exponent overflow) kind) := rfl

def loops : Stmt → List Stmt
  | s@(.while _ _ _ _) => [s]
  | .seq x y => loops x ++ loops y
  | .ite _ _ x y => loops x ++ loops y
  | _ => []

inductive Loop where | whole | fraction | exponent deriving DecidableEq, Repr

def loopCode : Loop → Stmt
  | .whole => whole
  | .fraction => (loops fraction).getD 0 .skip
  | .exponent => (loops exponent).getD 0 .skip

def prep (k : Loop) : Stmt := match loopCode k with | .while p _ _ _ => p | _ => .skip
def cond (k : Loop) : Expr := match loopCode k with | .while _ c _ _ => c | _ => .lit (.bool false)
def ann (k : Loop) : LoopAnn := match loopCode k with
  | .while _ _ a _ => a
  | _ => Scan.annotation
def body (k : Loop) : Stmt := match loopCode k with | .while _ _ _ b => b | _ => .skip

def flag : Loop → Name
  | .whole => "$shortCircuitResult84"
  | .fraction => "$shortCircuitResult124"
  | .exponent => "$shortCircuitResult190"

theorem loop_shape (k : Loop) : loopCode k = .while (prep k) (cond k) (ann k) (body k) := by
  cases k <;> rfl

theorem cond_shape (k : Loop) : cond k = .local (flag k) := by cases k <;> rfl

def line : Loop → Nat | .whole => 87 | .fraction => 92 | .exponent => 105
def invariantColumn : Loop → Nat | .whole => 36 | .fraction => 38 | .exponent => 40
def rankColumn : Loop → Nat | .whole => 73 | .fraction => 75 | .exponent => 77

def invariantSite (k : Loop) : Site := ⟨"lexer.lsr",line k,invariantColumn k,[]⟩
def rankSite (k : Loop) : Site := ⟨"lexer.lsr",line k,rankColumn k,[]⟩

theorem invariants_shape (k : Loop) : (ann k).invariants =
    [⟨.andThen (.andThen (.lit (.bool true)) (.lit (.bool true)))
      (.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289")))
        (.andThen (.lit (.bool true)) (.lit (.bool true)))),invariantSite k⟩,
     ⟨.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))
        (.binary .le .unsigned (.local "end@1289") (.len "b")),invariantSite k⟩] := by
  cases k <;> rfl

theorem rankchecks_shape (k : Loop) : (ann k).rankChecks =
    [⟨.andThen (.andThen (.lit (.bool true)) (.lit (.bool true)))
      (.safe .sub .unsigned (.local "end@1289") (.local "i@1393") 0 9007199254740991),rankSite k⟩] := by
  cases k <;> rfl

end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
