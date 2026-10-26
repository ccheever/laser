import S4Shape.V2.ScanJoint.TemplateSetup
import S4Shape.V2.ScanJoint.KindJoin

-- @ref LLP 0002.003#118-s4-the-route — finite template Option copies and literal refusal retain the actual post-call code.
namespace S4Shape.V2.ScanJoint.Quoted.Template
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanSplit.Quoted (left right testPrep testExpr)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def postBefore (variant : Bool) := left (left (left (post variant)))
def refusal (variant : Bool) := right (left (left (post variant)))
def receivers (variant : Bool) := right (left (post variant))
def success (variant : Bool) := right (post variant)
def normalEnv (r : EvalM (Symbolic.Env × Symbolic.Flow)) : Symbolic.Env :=
  match r with | .ok (e,.normal) => e | _ => []
def copiesEnv (variant : Bool) (tag : Bool) (payload pos finish : Nat) :=
  normalEnv (pureExec (Identifier.locals variant) keep (ScanSplit.Quoted.templateResultEnv tag payload pos finish) (copies variant))
def postEnv (variant : Bool) (tag : Bool) (payload pos finish : Nat) :=
  normalEnv (pureExec (Identifier.locals variant) keep (copiesEnv variant tag payload pos finish) (postBefore variant))
def testedEnv (variant : Bool) (tag : Bool) (payload pos finish : Nat) :=
  normalEnv (pureExec (Identifier.locals variant) keep (postEnv variant tag payload pos finish) (testPrep (refusal variant)))

def receivedEnv (variant : Bool) (tag : Bool) (payload pos finish : Nat) :=
  normalEnv (pureExec (Identifier.locals variant) keep (testedEnv variant tag payload pos finish) (receivers variant))

theorem post_shape (variant : Bool) : post variant = .seq (.seq (.seq (postBefore variant) (refusal variant)) (receivers variant)) (success variant) := by cases variant <;> rfl
theorem refusal_shape (variant : Bool) : refusal variant =
    .ite (testPrep (refusal variant)) (testExpr (refusal variant)) (.ret [.lit (u32 6)]) .skip := by cases variant <;> rfl

theorem copies_certificate (variant : Bool) (tag : Bool) (payload pos finish : Nat) :
    Symbolic.exec (Identifier.locals variant) keep Symbolic.noLengths (ScanSplit.Quoted.templateResultEnv tag payload pos finish)
      (copies variant) = .ok (copiesEnv variant tag payload pos finish,none) := by cases variant <;> rfl

theorem post_before_certificate (variant : Bool) (tag : Bool) (payload pos finish : Nat) :
    Symbolic.exec (Identifier.locals variant) keep Symbolic.noLengths (copiesEnv variant tag payload pos finish)
      (postBefore variant) = .ok (postEnv variant tag payload pos finish,none) := by cases variant <;> rfl

theorem test_certificate (variant : Bool) (tag : Bool) (payload pos finish : Nat) :
    pureExec (Identifier.locals variant) keep (postEnv variant tag payload pos finish) (testPrep (refusal variant)) =
      .ok (testedEnv variant tag payload pos finish,.normal) ∧
      Symbolic.eval (testedEnv variant tag payload pos finish) Symbolic.noLengths (testExpr (refusal variant)) = .ok (.bool (!tag)) := by
  cases variant <;> exact ⟨rfl,rfl⟩

theorem receivers_certificate (variant : Bool) (tag : Bool) (payload pos finish : Nat) :
    pureExec (Identifier.locals variant) keep (testedEnv variant tag payload pos finish) (receivers variant) =
      .ok (receivedEnv variant tag payload pos finish,.normal) := by cases variant <;> rfl

theorem success_certificate (variant : Bool) (payload pos finish : Nat) :
    ∃ out, pureExec (Identifier.locals variant) Color.keep (receivedEnv variant true payload pos finish) (success variant) = .ok (out,.normal) ∧
      Symbolic.read out "i@1393" = .ok (u64 payload) ∧ Symbolic.read out "kind@1773" = .ok (u32 4) := by
  cases variant <;> exact ⟨_,rfl,rfl,rfl⟩

#print axioms test_certificate
#print axioms success_certificate
end S4Shape.V2.ScanJoint.Quoted.Template
