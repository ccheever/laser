import S4Shape.V2.ScanJoint.ColorAtAtom
import S4Shape.V2.ScanJoint.ControlStep

-- @ref LLP 0002.003#118-s4-the-route — cut color acceptance before its literal refusal, keeping returns visible to the joint relation.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanSplit.Quoted (left right testPrep testExpr)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def postCode (variant : Bool) := if variant then post else ScanSplit.Quoted.colorPost
def countInit (variant : Bool) := left (postCode variant)
def countSet (variant : Bool) := left (left (right (postCode variant)))
def refuse (variant : Bool) := right (left (right (postCode variant)))
def kindCode (variant : Bool) := right (right (postCode variant))
def acceptPrep (variant : Bool) := testPrep (refuse variant)
def acceptCondition (variant : Bool) := testExpr (refuse variant)
def countInput (variant : Bool) (begin next finish : Nat) : Symbolic.Env :=
  if variant then ScanSplit.Quoted.colorCaptureInput begin next finish else ScanSplit.Quoted.colorPostInput begin next finish
def countInitOut (variant : Bool) (begin next finish count : Nat) : Symbolic.Env :=
  if variant then countInput variant begin next finish else
    ("$initializer311",u64 count) :: ("$rhs310",u64 1) :: ("$lhs309",u64 (next-begin)) :: countInput variant begin next finish
def countOut (variant : Bool) (begin next finish count : Nat) : Symbolic.Env :=
  ("count@3768",u64 count) :: countInitOut variant begin next finish count

theorem post_shape (variant : Bool) : postCode variant =
    .seq (countInit variant) (.seq (.seq (countSet variant) (refuse variant)) (kindCode variant)) := by cases variant <;> rfl
theorem refuse_shape (variant : Bool) : refuse variant =
    .ite (acceptPrep variant) (acceptCondition variant) (.ret [.lit (u32 7)]) .skip := by cases variant <;> rfl
theorem condition_cut (variant : Bool) : acceptCondition variant = .boolNot (.local "$shortCircuitResult360") := by cases variant <;> rfl

macro "joint_color_count_certificate" : tactic => `(tactic| (
  repeat' first
  | joint_control_step
  | solve | simp (disch := omega) [*,countInput,countInitOut,countOut,
      ScanSplit.Quoted.colorCaptureInput,ScanSplit.Quoted.colorPostInput,
      postKeep,ScanSplit.Quoted.routeKeep,Scan.scanKeep,Scan.scanReadonly,
      Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,Ty.accepts,Value.asBool,
      Width.bits,u64,unsigned_sub,ofNat64_sub,Bind.bind,Except.bind,Pure.pure,Except.pure,
      BEq.beq,instBEqWidth.beq] <;> (first | rfl | omega | constructor <;> rfl)
  | solve | rfl))

theorem count_init_certificate (variant : Bool) (begin next finish count : Nat)
    (relation : next = begin+count+1) (small : next ≤ 16777214) :
    pureExec (Identifier.locals variant) postKeep (countInput variant begin next finish) (countInit variant) =
      .ok (countInitOut variant begin next finish count,.normal) := by
  have safe := safe_size_sub (next-begin) 1 (by omega) (by omega)
  have sub1 := ScanSplit.Quoted.sub_eval next begin (by omega) (by omega)
  have sub2 := ScanSplit.Quoted.sub_eval (next-begin) 1 (by omega) (by omega)
  have countEq : next-begin-1 = count := by omega
  subst next
  cases variant
  all_goals
    change execControl _ _ _ _ _ _ = _
    joint_color_count_certificate

theorem count_set_certificate (variant : Bool) (begin next finish count : Nat)
    (relation : next = begin+count+1) (small : next ≤ 16777214) :
    pureExec (Identifier.locals variant) postKeep (countInitOut variant begin next finish count) (countSet variant) =
      .ok (countOut variant begin next finish count,.normal) := by
  have sub1 := ScanSplit.Quoted.sub_eval next begin (by omega) (by omega)
  have sub2 := ScanSplit.Quoted.sub_eval (next-begin) 1 (by omega) (by omega)
  have countEq : next-begin-1 = count := by omega
  subst next
  cases variant
  all_goals
    change execControl _ _ _ _ _ _ = _
    joint_color_count_certificate

theorem kind_code_certificate (variant : Bool) (e : Symbolic.Env) :
    ∃ out, pureExec (Identifier.locals variant) postKeep e (kindCode variant) = .ok (out,.normal) ∧
      Symbolic.read out "kind@1773" = .ok (u32 5) := by
  cases variant <;> exact ⟨_,rfl,rfl⟩

#print axioms count_init_certificate
#print axioms count_set_certificate
end S4Shape.V2.ScanJoint.Quoted.Color
