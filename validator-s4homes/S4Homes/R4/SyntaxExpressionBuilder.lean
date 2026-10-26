import S4Homes.Statements
import S4Homes.R4.SyntaxBuilder

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/ExpressionBuilder.lean`; S3 source stays unchanged.
[inferred] Expression builder framing is separate from expression execution.
-- @ref LLP 0002.003#34-producers — later expression syntax cannot remove emitted code or metadata.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false
attribute [local irreducible] Growing StateT.bind StateT.pure StateT.lift expression

theorem growing_unary (ctx : Context) (depth : Nat) (op : UnOp) (sign : Signedness) (arg : Expr)
    (harg : Growing (expression ctx (depth+1) arg)) :
    Growing (expression ctx depth (.unary op sign arg)) := by
  rewrite [expression.eq_def]
  dsimp only
  repeat' first
    | assumption
    | exact growing_pure _
    | exact growing_ins _
    | exact growing_normalize _ _
    | exact growing_signed _ _ _
    | exact growing_throw _
    | exact growing_lift _
    | apply growing_bind
    | (intro)
    | split

set_option maxHeartbeats 1000000 in
theorem growing_expression (ctx : Context) (depth : Nat) (expr : Expr) :
    Growing (expression ctx depth expr) := by
  cases expr
  case' lit value => cases value
  case' unary op sign arg =>
    have argGrow := growing_expression ctx (depth+1) arg
  case' binary op sign lhs rhs =>
    have lhsGrow := growing_expression ctx (depth+1) lhs
    have rhsGrow := growing_expression ctx (depth+1) rhs
  case' andThen lhs rhs =>
    have lhsGrow := growing_expression ctx (depth+1) lhs
    have rhsGrow := growing_expression ctx (depth+1) rhs
  case' orElse lhs rhs =>
    have lhsGrow := growing_expression ctx (depth+1) lhs
    have rhsGrow := growing_expression ctx (depth+1) rhs
  case' boolNot arg =>
    have argGrow := growing_expression ctx (depth+1) arg
  case' cast width sign arg =>
    have argGrow := growing_expression ctx (depth+1) arg
  case' inRange sign arg lo hi =>
    have argGrow := growing_expression ctx (depth+1) arg
  all_goals rewrite [expression.eq_def]
  all_goals dsimp only
  all_goals repeat' first
    | contradiction
    | assumption
    | exact growing_pure _
    | exact growing_ins _
    | exact growing_emit _
    | exact growing_fresh
    | exact growing_constant _ _
    | exact growing_move _ _
    | exact growing_slot _ _ _ _
    | exact growing_normalize _ _
    | exact growing_signed _ _ _
    | exact growing_readHome _ _ _ _
    | exact growing_bufferPart _ _ _ _
    | exact growing_throw _
    | exact growing_lift _
    | apply growing_bind
    | (intro)
    | split

termination_by structural expr

#print axioms growing_expression
#print axioms growing_unary
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
