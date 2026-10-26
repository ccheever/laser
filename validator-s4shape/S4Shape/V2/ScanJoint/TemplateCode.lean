import S4Shape.V2.ScanJoint.ReadPair
import S4Shape.V2.ScanJoint.QuotedEntry
import Validator.Showcase.LexerCore.ScanQuotedColor.TemplateCode

-- @ref LLP 0002.003#118-s4-the-route — literal template setup exposes the existing scratch coordinate before the callee row.
namespace S4Shape.V2.ScanJoint.Quoted.Template
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanSplit.Quoted (left right)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def before (variant : Bool) := left (left (arm variant .template))
def argument (variant : Bool) := left (left (right (left (arm variant .template))))
def call (variant : Bool) := right (left (right (left (arm variant .template))))
def copies (variant : Bool) := right (right (left (arm variant .template)))
def post (variant : Bool) := right (arm variant .template)
def keep := ScanSplit.Quoted.routeKeep
def beforeEnv (variant : Bool) (ntok pos finish : Nat) : Symbolic.Env :=
  if variant then ("scratch_start@3421",u64 ntok) :: ScanSplit.Quoted.templateInput ntok pos finish
  else ScanSplit.Quoted.templateBeforeEnv ntok pos finish
def callEnv (variant : Bool) (ntok pos finish : Nat) : Symbolic.Env :=
  if variant then beforeEnv variant ntok pos finish else ScanSplit.Quoted.templateArgEnv ntok pos finish

theorem arm_shape (variant : Bool) : arm variant .template =
    .seq (.seq (before variant) (.seq (.seq (argument variant) (call variant)) (copies variant))) (post variant) := by cases variant <;> rfl

theorem before_certificate (variant : Bool) (ntok pos finish : Nat) :
    Symbolic.exec (Identifier.locals variant) keep Symbolic.noLengths (ScanSplit.Quoted.templateInput ntok pos finish)
      (before variant) = .ok (beforeEnv variant ntok pos finish,none) := by cases variant <;> rfl

theorem argument_certificate (variant : Bool) (ntok pos finish : Nat) :
    Symbolic.exec (Identifier.locals variant) keep Symbolic.noLengths (beforeEnv variant ntok pos finish)
      (argument variant) = .ok (callEnv variant ntok pos finish,none) := by cases variant <;> rfl

theorem scratch_read (variant : Bool) (ntok pos finish : Nat) :
    Symbolic.read (callEnv variant ntok pos finish) "scratch_start@3421" = .ok (u64 ntok) := by cases variant <;> rfl

#print axioms before_certificate
#print axioms argument_certificate
end S4Shape.V2.ScanJoint.Quoted.Template
