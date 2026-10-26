import S4Homes.Recipe.R4.Function
import S4Homes.R4.SyntaxModular

/-!
[observed] Ports the matching proved `S4Homes/R4/SyntaxModular.lean` row.
[inferred] Only configured builders and expression slices vary; primitive
syntax laws, the defined-only home relation and runtime recipes are reused.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved homes row to atomic operands.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R4.Syntax
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

attribute [local irreducible] Modular StateT.bind StateT.pure StateT.lift recipeExpression

-- The wide branch erases recipe flags before using the incumbent home law.
theorem modular_readHome (options : LoweringOptions) (frame : FunctionFrame)
    (home : Home) (dst : Arm64.Reg) : Modular (readHome options frame home dst) := by
  by_cases wide : options.wideHomes = true
  · rw [readHome_options options wide]
    exact R4.Syntax.modular_readHome _ _ _ _
  · exact R4.Syntax.modular_readHome _ _ _ _

theorem modular_binaryAction (ty : Ty) (op : BinOp) (sign : Signedness) :
    Modular (R3.ExpressionProof.binaryAction ty op sign) := by
  unfold R3.ExpressionProof.binaryAction
  repeat' first
    | exact modular_pure _
    | exact modular_ins _
    | exact modular_normalize _ _
    | exact modular_signed _ _ _
    | exact modular_throw _
    | apply modular_bind
    | (intro)
    | split

theorem modular_prepareRight (ctx : S4Homes.Context) (depth : Nat) (rhs : Expr)
    (hr : Modular (recipeExpression ctx (depth+1) rhs)) :
    Modular (prepareRight ctx depth rhs) := by
  cases rhs
  case' lit value => cases value
  all_goals unfold prepareRight fallbackRight
  all_goals repeat' first
    | assumption
    | exact modular_pure _
    | exact modular_constant _ _
    | exact modular_move _ _
    | exact modular_slot _ _ _ _
    | exact modular_readHome _ _ _ _
    | exact modular_bufferPart _ _ _ _
    | exact modular_lift _
    | apply modular_bind
    | (intro)
    | split

theorem modular_unary (ctx : S4Homes.Context) (depth : Nat) (op : UnOp) (sign : Signedness) (arg : Expr)
    (harg : Modular (recipeExpression ctx (depth+1) arg)) :
    Modular (recipeExpression ctx depth (.unary op sign arg)) := by
  rewrite [recipeExpression.eq_def]
  dsimp only
  repeat' first
    | assumption
    | exact modular_pure _
    | exact modular_ins _
    | exact modular_normalize _ _
    | exact modular_signed _ _ _
    | exact modular_throw _
    | exact modular_lift _
    | apply modular_bind
    | (intro)
    | split

set_option maxHeartbeats 1000000 in
theorem modular_expression (ctx : S4Homes.Context) (depth : Nat) (expr : Expr) :
    Modular (recipeExpression ctx depth expr) := by
  cases expr
  case' lit value => cases value
  case' unary op sign arg =>
    have argGrow := modular_expression ctx (depth+1) arg
  case binary op sign lhs rhs =>
    have lhsGrow := modular_expression ctx (depth+1) lhs
    have rhsGrow := modular_expression ctx (depth+1) rhs
    rw [binary_factor]
    repeat' first
      | assumption
      | exact modular_binaryAction _ _ _
      | exact modular_prepareRight _ _ _ rhsGrow
      | exact modular_pure _
      | exact modular_throw _
      | exact modular_lift _
      | apply modular_bind
      | (intro)
      | split
  case' andThen lhs rhs =>
    have lhsGrow := modular_expression ctx (depth+1) lhs
    have rhsGrow := modular_expression ctx (depth+1) rhs
  case' orElse lhs rhs =>
    have lhsGrow := modular_expression ctx (depth+1) lhs
    have rhsGrow := modular_expression ctx (depth+1) rhs
  case' boolNot arg =>
    have argGrow := modular_expression ctx (depth+1) arg
  case' cast width sign arg =>
    have argGrow := modular_expression ctx (depth+1) arg
  case' inRange sign arg lo hi =>
    have argGrow := modular_expression ctx (depth+1) arg
  all_goals rewrite [recipeExpression.eq_def]
  all_goals dsimp only
  all_goals repeat' first
    | contradiction
    | assumption
    | exact modular_pure _
    | exact modular_ins _
    | exact modular_emit _
    | exact modular_fresh
    | exact modular_constant _ _
    | exact modular_move _ _
    | exact modular_slot _ _ _ _
    | exact modular_normalize _ _
    | exact modular_signed _ _ _
    | exact modular_readHome _ _ _ _
    | exact modular_bufferPart _ _ _ _
    | exact modular_throw _
    | exact modular_lift _
    | apply modular_bind
    | (intro)
    | split

termination_by structural expr


end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
