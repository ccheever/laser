import S4Shape.V2.Scan.Whitespace
import Validator.Showcase.LexerCore.ScanDecimal.Endpoint

/-!
[observed] Projections of the literal V2 decimal arm and its three loops.
-- @ref LLP 0002.003#118-s4-the-route — isolate decimal lockstep instances from optimizer evaluation.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open ScanDecimal (Loop left right yes setup test loops)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def route : Stmt := match rightTail with
  | .seq (.seq _ (.seq (.seq route _) _)) _ => route | _ => .skip

def numeric : Stmt := match route with | .ite _ _ _ no => no | _ => .skip

def arm : Stmt := yes numeric

def whole : Stmt := left (left (left arm))
def fraction : Stmt := right (left (left arm))
def exponentInit : Stmt := right (left arm)
def overflow : Stmt := right (left (right arm))
def kind : Stmt := right (right arm)
def exponent : Stmt := left (left (right arm))
def loopCode : Loop → Stmt
  | .whole => whole
  | .fraction => (loops fraction).getD 0 .skip
  | .exponent => (loops exponent).getD 0 .skip

def prep (k : Loop) : Stmt := match loopCode k with | .while p _ _ _ => p | _ => .skip
def cond (k : Loop) : Expr := match loopCode k with | .while _ c _ _ => c | _ => .lit (.bool false)
def ann (k : Loop) : LoopAnn := match loopCode k with | .while _ _ a _ => a | _ => expectedAnnotation
def body (k : Loop) : Stmt := match loopCode k with | .while _ _ _ b => b | _ => .skip

theorem loop_shape (k : Loop) : loopCode k = .while (prep k) (cond k) (ann k) (body k) := by
  cases k <;> rfl
end S4Shape.V2.ScanProgress.Decimal

namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open ScanDecimal (Loop)

theorem cond_shape (k : Loop) : cond k = .local (ScanDecimal.flag k) := by cases k <;> rfl

theorem invariants_shape (k : Loop) : (ann k).invariants =
    [⟨.orElse (.boolNot (.binary .le .unsigned (.local "i@1393") (.local "end@1289")))
      (.lit (.bool true)),ScanDecimal.invariantSite k⟩,
     ⟨.andThen (.binary .le .unsigned (.local "i@1393") (.local "end@1289"))
       (.binary .le .unsigned (.local "end@1289") (.len "b")),ScanDecimal.invariantSite k⟩] := by
  cases k <;> rfl

theorem rankchecks_shape (k : Loop) : (ann k).rankChecks =
    [⟨.safe .sub .unsigned (.local "end@1289") (.local "i@1393") 0 9007199254740991,
      ScanDecimal.rankSite k⟩] := by cases k <;> rfl
end S4Shape.V2.ScanProgress.Decimal
