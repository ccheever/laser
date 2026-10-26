import S4Shape.V2.ScanJoint.DecimalTailCode
import S4Shape.V2.ScanJoint.ControlSelect

-- @ref LLP 0002.003#118-s4-the-route — pin the accepted-exponent prefix up to the actual number_overflows call.
namespace S4Shape.V2.ScanJoint.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanSplit.IdentPunct (pickFirst pickSecond pickPrep pickYes pickNo)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def overflowPrep (variant : Bool) := pickPrep (overflow variant)
def overflowFirst (variant : Bool) := pickFirst (overflowPrep variant)
def overflowRest (variant : Bool) := pickSecond (overflowPrep variant)
def overflowSecond (variant : Bool) := pickFirst (overflowRest variant)
def overflowLook (variant : Bool) := pickSecond (overflowRest variant)
def overflowArm (variant : Bool) := pickYes (overflowLook variant)
def overflowArgs (variant : Bool) := pickFirst (overflowArm variant)
def overflowPair (variant : Bool) := pickSecond (overflowArm variant)
def overflowCall (variant : Bool) := pickFirst (overflowPair variant)
def overflowCopy (variant : Bool) := pickSecond (overflowPair variant)
def overflowTest (_variant : Bool) : Expr := .local "$shortCircuitResult203"
def overflowLookTest (variant : Bool) : Expr := .local (if variant then "exponent@2293" else "$shortCircuitLeft202")

theorem overflow_shape (variant : Bool) : overflow variant =
    .ite (overflowPrep variant) (overflowTest variant) (.ret [.lit (u32 3)]) .skip := by cases variant <;> rfl
theorem overflow_prep_shape (variant : Bool) : overflowPrep variant =
    .seq (overflowFirst variant) (overflowRest variant) := by cases variant <;> rfl
theorem overflow_rest_shape (variant : Bool) : overflowRest variant =
    .seq (overflowSecond variant) (overflowLook variant) := by cases variant <;> rfl
theorem overflow_look_shape (variant : Bool) : overflowLook variant =
    .ite .skip (overflowLookTest variant) (overflowArm variant) .skip := by cases variant <;> rfl
theorem overflow_arm_shape (variant : Bool) : overflowArm variant =
    .seq (overflowArgs variant) (overflowPair variant) := by cases variant <;> rfl
theorem overflow_pair_shape (variant : Bool) : overflowPair variant =
    .seq (overflowCall variant) (overflowCopy variant) := by cases variant <;> rfl

def overflowInput (begin next : Nat) : Symbolic.Env :=
  [("exponent@2293",.bool true),("begin@1610",u64 begin),("i@1393",u64 next)]
def firstOut (variant : Bool) (begin next : Nat) : Symbolic.Env :=
  if variant then overflowInput begin next else ("$shortCircuitLeft202",.bool true) :: overflowInput begin next
def secondOut (variant : Bool) (begin next : Nat) : Symbolic.Env :=
  ("$shortCircuitResult203",.bool true) :: firstOut variant begin next
def argsOut (variant : Bool) (begin next : Nat) : Symbolic.Env :=
  if variant then secondOut variant begin next else
    ("$callArgument205",u64 next) :: ("$callArgument204",u64 begin) :: secondOut variant begin next

theorem overflow_first_certificate (variant : Bool) (begin next : Nat) :
    pureExec (Identifier.locals variant) tailKeep (overflowInput begin next) (overflowFirst variant) =
      .ok (firstOut variant begin next,.normal) := by
  cases variant
  all_goals
    change execControl _ _ _ _ _ _ = _
    repeat' first
    | joint_control_step
    | solve | simp [overflowInput,firstOut,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,
        tailKeep,Scan.scanKeep,Scan.scanReadonly,Ty.accepts,Value.asBool,Bind.bind,Except.bind,
        Pure.pure,Except.pure] <;> (first | rfl | constructor <;> rfl)
    | solve | rfl

theorem overflow_second_certificate (variant : Bool) (begin next : Nat) :
    pureExec (Identifier.locals variant) tailKeep (firstOut variant begin next) (overflowSecond variant) =
      .ok (secondOut variant begin next,.normal) := by
  cases variant
  all_goals
    change execControl _ _ _ _ _ _ = _
    repeat' first
    | joint_control_step
    | solve | simp [overflowInput,firstOut,secondOut,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,
        tailKeep,Scan.scanKeep,Scan.scanReadonly,Ty.accepts,Value.asBool,Bind.bind,Except.bind,
        Pure.pure,Except.pure] <;> (first | rfl | constructor <;> rfl)
    | solve | rfl

theorem overflow_look_test (variant : Bool) (begin next : Nat) :
    Symbolic.eval (secondOut variant begin next) noLengths (overflowLookTest variant) = .ok (.bool true) := by
  cases variant <;> rfl

theorem overflow_args_certificate (variant : Bool) (begin next : Nat) :
    pureExec (Identifier.locals variant) tailKeep (secondOut variant begin next) (overflowArgs variant) =
      .ok (argsOut variant begin next,.normal) := by
  cases variant
  all_goals
    change execControl _ _ _ _ _ _ = _
    repeat' first
    | joint_control_step
    | solve | simp [overflowInput,firstOut,secondOut,argsOut,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,
        tailKeep,Scan.scanKeep,Scan.scanReadonly,Ty.accepts,Value.asBool,u64,Bind.bind,Except.bind,
        Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq] <;> (first | rfl | constructor <;> rfl)
    | solve | rfl

#print axioms overflow_args_certificate
end S4Shape.V2.ScanJoint.Decimal
