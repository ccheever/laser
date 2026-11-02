import CheckCost.Mirror.Statements

-- @ref LLP 0010.002#3-stages — share lowering of all structured statement forms.
namespace CheckCost.Mirror
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
open ConcreteCertificate (state item node call)
set_option maxRecDepth 10000
set_option maxHeartbeats 400000
set_option linter.unusedSimpArgs false

theorem statement_eq (ctx : Lower.FragmentV1Alloc.Context) (path : List Nat)
    (e : Lower.FragmentV1Alloc.Exits) (continuation : ControlPoint) (stmt : Stmt) :
    Related (Certificate.statement (context ctx) path (exits e) continuation stmt)
      (Lower.FragmentV1Alloc.statement ctx path e continuation stmt) := by
  cases stmt
  all_goals unfold Certificate.statement Lower.FragmentV1Alloc.statement
  all_goals repeat' first
    | (mirror_head "Validator.Lower.FragmentV1.Certificate.statement"; mirror_using statement_eq)
    | mirror_using addNode_eq
    | apply fieldAddress_eq
    | apply call_eq
    | (simp only [fieldLayout_eq])
    | mirror_step
termination_by structural stmt

#print axioms statement_eq
end CheckCost.Mirror
