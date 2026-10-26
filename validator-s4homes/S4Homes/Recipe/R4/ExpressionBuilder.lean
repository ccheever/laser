import S4Homes.R4.SyntaxExpressionBuilder
import S4Homes.Recipe.R4.BinarySyntax

/-!
[observed] Ports the matching proved `S4Homes/R4/SyntaxExpressionBuilder.lean` row.
[inferred] Only the expression/statement builder selects the atomic recipe;
the allocator state, primitive syntax laws and runtime relation are reused.
-- @ref LLP 0002.003#118-s4-the-route — transport proved homes rows to atomic operands.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R4.Syntax
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

attribute [local irreducible] Growing StateT.bind StateT.pure StateT.lift recipeExpression

-- The wide branch erases recipe flags before using the incumbent home law.
theorem growing_readHome (options : LoweringOptions) (frame : FunctionFrame)
    (home : Home) (dst : Arm64.Reg) : Growing (readHome options frame home dst) := by
  by_cases wide : options.wideHomes = true
  · rw [readHome_options options wide]
    exact R4.Syntax.growing_readHome _ _ _ _
  · exact R4.Syntax.growing_readHome _ _ _ _

theorem growing_binaryAction (ty : Ty) (op : BinOp) (sign : Signedness) :
    Growing (R3.ExpressionProof.binaryAction ty op sign) := by
  unfold R3.ExpressionProof.binaryAction
  repeat' first
    | exact growing_pure _
    | exact growing_ins _
    | exact growing_normalize _ _
    | exact growing_signed _ _ _
    | exact growing_throw _
    | apply growing_bind
    | (intro)
    | split

theorem growing_prepareRight (ctx : S4Homes.Context) (depth : Nat) (rhs : Expr)
    (hr : Growing (recipeExpression ctx (depth+1) rhs)) :
    Growing (prepareRight ctx depth rhs) := by
  cases rhs
  case' lit value => cases value
  all_goals unfold prepareRight fallbackRight
  all_goals repeat' first
    | assumption
    | exact growing_pure _
    | exact growing_constant _ _
    | exact growing_move _ _
    | exact growing_slot _ _ _ _
    | exact growing_readHome _ _ _ _
    | exact growing_bufferPart _ _ _ _
    | exact growing_lift _
    | apply growing_bind
    | (intro)
    | split

theorem growing_unary (ctx : Context) (depth : Nat) (op : UnOp) (sign : Signedness) (arg : Expr)
    (harg : Growing (recipeExpression ctx (depth+1) arg)) :
    Growing (recipeExpression ctx depth (.unary op sign arg)) := by
  rewrite [recipeExpression.eq_def]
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
    Growing (recipeExpression ctx depth expr) := by
  cases expr
  case' lit value => cases value
  case' unary op sign arg =>
    have argGrow := growing_expression ctx (depth+1) arg
  case binary op sign lhs rhs =>
    have lhsGrow := growing_expression ctx (depth+1) lhs
    have rhsGrow := growing_expression ctx (depth+1) rhs
    rw [binary_factor]
    repeat' first
      | assumption
      | exact growing_binaryAction _ _ _
      | exact growing_prepareRight _ _ _ rhsGrow
      | exact growing_pure _
      | exact growing_throw _
      | exact growing_lift _
      | apply growing_bind
      | (intro)
      | split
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
  all_goals rewrite [recipeExpression.eq_def]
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
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
