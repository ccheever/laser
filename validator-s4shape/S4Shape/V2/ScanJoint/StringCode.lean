import S4Shape.V2.ScanJoint.ColorOrigin
import Validator.Showcase.LexerCore.ScanQuotedColor.QuoteArm

-- @ref LLP 0002.003#118-s4-the-route — isolate the string loop from its actual scalar initialization and literal refusal tail.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open ScanSplit.Quoted (left right testPrep testExpr)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def initialization (variant : Bool) := left (arm variant .stringLiteral)
def closedInit (variant : Bool) := left (left (right (arm variant .stringLiteral)))
def loop (variant : Bool) := right (left (right (arm variant .stringLiteral)))
def after (variant : Bool) := right (right (arm variant .stringLiteral))
def refusal (variant : Bool) := left (after variant)
def kindCode (variant : Bool) := right (after variant)
def tailKeep := ScanSplit.Quoted.routeKeep

theorem arm_shape (variant : Bool) : arm variant .stringLiteral =
    .seq (initialization variant) (.seq (.seq (closedInit variant) (loop variant)) (after variant)) := by cases variant <;> rfl
theorem after_shape (variant : Bool) : after variant = .seq (refusal variant) (kindCode variant) := by cases variant <;> rfl
theorem refusal_shape (variant : Bool) : refusal variant =
    .ite (testPrep (refusal variant)) (testExpr (refusal variant)) (.ret [.lit (u32 5)]) .skip := by cases variant <;> rfl

theorem init_certificate (a : EntryInput) (m : Mem) (pos finish : Nat)
    (hn : a.n ≤ 16777214) (inside : pos < finish) (bound : finish ≤ a.n) :
    ∃ out, Color.exec a m (Color.env pos finish) (initialization true) = .ok (out,.normal) ∧
      Symbolic.read out "i@1393" = .ok (u64 (pos+1)) := by
  have safe := safe_size_add pos 1 (by omega)
  have sum : BitVec.ofNat 64 pos + BitVec.ofNat 64 1 = BitVec.ofNat 64 (pos+1) := (BitVec.ofNat_add pos 1).symm
  refine ⟨_,(by change execControl _ _ _ _ _ _ = _; joint_color_certificate),?_⟩
  simp [Symbolic.read,List.find?,Option.toExcept,Color.env,u64,sum]

theorem closed_certificate (a : EntryInput) (m : Mem) (pos finish : Nat) :
    ∃ out, Color.exec a m (Color.env (pos+1) finish) (closedInit true) = .ok (out,.normal) ∧
      Symbolic.read out "closed@2835" = .ok (.bool false) ∧
      Symbolic.read out "i@1393" = .ok (u64 (pos+1)) := by exact ⟨_,rfl,rfl,rfl⟩

theorem refusal_certificate (variant : Bool) (closed : Bool) :
    ∃ out, pureExec (Identifier.locals variant) tailKeep
      [("closed@2835",.bool closed)] (testPrep (refusal variant)) = .ok (out,.normal) ∧
      CoreRules.Symbolic.eval out CoreRules.Symbolic.noLengths (testExpr (refusal variant)) = .ok (.bool (!closed)) := by
  cases variant <;> cases closed <;> exact ⟨_,rfl,rfl⟩

theorem kind_certificate (variant : Bool) :
    ∃ out, pureExec (Identifier.locals variant) tailKeep [] (kindCode variant) = .ok (out,.normal) ∧
      CoreRules.Symbolic.read out "kind@1773" = .ok (u32 3) := by
  cases variant <;> exact ⟨_,rfl,rfl⟩

#print axioms init_certificate
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
