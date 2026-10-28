import S6.ScanLine.RecordTransport.Contexts

/-!
[inferred] Scalar operations observe identical constructors and retain exact
kinds. Selection alone observes records, through the lookup relation.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic record-order expression transport.
-/
namespace S6.ScanLine.RecordTransport
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem unary_value (related : ValueRel x y) :
    EvalRel ValueRel (unaryValue op x) (unaryValue op y) := by
  cases related with
  | same => exact eval_refl
  | record => cases op <;> exact .error _

theorem apply_unary (related : ValueRel x y) :
    EvalRel ValueRel (applyUnary op x) (applyUnary op y) := by
  cases op with
  | unary op => exact unary_value related
  | select field => exact get_field related
  | _ =>
    cases related with
    | same => exact eval_refl
    | record => exact .error _

theorem binary_value (left : ValueRel x x') (right : ValueRel y y') :
    EvalRel ValueRel (checkedBinary op x y) (checkedBinary op x' y') := by
  cases left with
  | same value =>
    cases right with
    | same => exact eval_refl
    | record => cases x <;> exact .error _
  | record => cases right with
    | same value => cases y <;> exact .error _
    | record => exact .error _

#print axioms apply_unary
#print axioms binary_value
end S6.ScanLine.RecordTransport
