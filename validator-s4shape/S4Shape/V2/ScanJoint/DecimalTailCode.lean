import S4Shape.V2.ScanJoint.DecimalPoint
import S4Shape.V2.ScanJoint.ControlStep

-- @ref LLP 0002.003#118-s4-the-route — finite overflow and kind certificates for the literal and frozen decimal tails.
namespace S4Shape.V2.ScanJoint.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

def tailKeep : List Name := Scan.scanKeep ++ ["begin@1610","exponent@2293"]
def overflow (variant : Bool) : Stmt := if variant then ScanProgress.Decimal.overflow else ScanDecimal.overflow
def kind (variant : Bool) : Stmt := if variant then ScanProgress.Decimal.kind else ScanDecimal.kind

theorem no_exponent_certificate (variant : Bool) :
    ∃ out, pureExec (Identifier.locals variant) tailKeep [("exponent@2293",.bool false)] (overflow variant) =
      .ok (out,.normal) := by
  refine ⟨if variant then [("$shortCircuitResult203",.bool false),("exponent@2293",.bool false)]
    else [("$shortCircuitResult203",.bool false),("$shortCircuitLeft202",.bool false),("exponent@2293",.bool false)],?_⟩
  cases variant
  all_goals
    change execControl _ _ _ _ _ _ = _
    repeat' first
    | joint_control_step
    | solve | simp [Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,tailKeep,Scan.scanKeep,
        Scan.scanReadonly,Ty.accepts,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,
        BEq.beq,instBEqWidth.beq] <;> (first | rfl | constructor <;> rfl)
    | solve | rfl

theorem kind_certificate (variant : Bool) :
    ∃ out, pureExec (Identifier.locals variant) tailKeep [] (kind variant) = .ok (out,.normal) ∧
      Symbolic.read out "kind@1773" = .ok (u32 2) := by
  refine ⟨if variant then [("kind@1773",u32 2)] else [("kind@1773",u32 2),("$assignmentRhs207",u32 2)],?_,by cases variant <;> rfl⟩
  cases variant
  all_goals
    change execControl _ _ _ _ _ _ = _
    repeat' first
    | joint_control_step
    | solve | simp [Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,tailKeep,Scan.scanKeep,
        Scan.scanReadonly,u32,Ty.accepts,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,
        BEq.beq,instBEqWidth.beq] <;> (first | rfl | constructor <;> rfl)
    | solve | rfl

#print axioms no_exponent_certificate
#print axioms kind_certificate
end S4Shape.V2.ScanJoint.Decimal
