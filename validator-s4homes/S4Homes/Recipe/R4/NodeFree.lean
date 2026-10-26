import S4Homes.Recipe.R4.Function
import S4Homes.R4.SyntaxNodeFree
import S4Homes.Recipe.R4.Modular

/-!
[observed] Ports the matching proved `S4Homes/R4/SyntaxNodeFree.lean` row.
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

attribute [local irreducible] NodeFree StateT.bind StateT.pure StateT.lift recipeExpression

-- The wide branch erases recipe flags before using the incumbent home law.
theorem nodeFree_readHome (options : LoweringOptions) (frame : FunctionFrame)
    (home : Home) (dst : Arm64.Reg) : NodeFree (readHome options frame home dst) := by
  by_cases wide : options.wideHomes = true
  · rw [readHome_options options wide]
    exact R4.Syntax.nodeFree_readHome _ _ _ _
  · exact R4.Syntax.nodeFree_readHome _ _ _ _

theorem nodeFree_binaryAction (ty : Ty) (op : BinOp) (sign : Signedness) :
    NodeFree (R3.ExpressionProof.binaryAction ty op sign) := by
  unfold R3.ExpressionProof.binaryAction
  repeat' first
    | exact nodeFree_pure _
    | exact nodeFree_ins _
    | exact nodeFree_normalize _ _
    | exact nodeFree_signed _ _ _
    | exact nodeFree_throw _
    | apply nodeFree_bind
    | (intro)
    | split

theorem nodeFree_prepareRight (ctx : S4Homes.Context) (depth : Nat) (rhs : Expr)
    (hr : NodeFree (recipeExpression ctx (depth+1) rhs)) :
    NodeFree (prepareRight ctx depth rhs) := by
  cases rhs
  case' lit value => cases value
  all_goals unfold prepareRight fallbackRight
  all_goals repeat' first
    | assumption
    | exact nodeFree_pure _
    | exact nodeFree_constant _ _
    | exact nodeFree_move _ _
    | exact nodeFree_slot _ _ _ _
    | exact nodeFree_readHome _ _ _ _
    | exact nodeFree_bufferPart _ _ _ _
    | exact nodeFree_lift _
    | apply nodeFree_bind
    | (intro)
    | split

theorem nodeFree_unary (ctx : S4Homes.Context) (depth : Nat) (op : UnOp) (sign : Signedness) (arg : Expr)
    (harg : NodeFree (recipeExpression ctx (depth+1) arg)) :
    NodeFree (recipeExpression ctx depth (.unary op sign arg)) := by
  rewrite [recipeExpression.eq_def]
  dsimp only
  repeat' first
    | assumption
    | exact nodeFree_pure _
    | exact nodeFree_ins _
    | exact nodeFree_normalize _ _
    | exact nodeFree_signed _ _ _
    | exact nodeFree_throw _
    | exact nodeFree_lift _
    | apply nodeFree_bind
    | (intro)
    | split

set_option maxHeartbeats 1000000 in
theorem nodeFree_expression (ctx : S4Homes.Context) (depth : Nat) (expr : Expr) :
    NodeFree (recipeExpression ctx depth expr) := by
  cases expr
  case' lit value => cases value
  case' unary op sign arg =>
    have argGrow := nodeFree_expression ctx (depth+1) arg
  case binary op sign lhs rhs =>
    have lhsGrow := nodeFree_expression ctx (depth+1) lhs
    have rhsGrow := nodeFree_expression ctx (depth+1) rhs
    rw [binary_factor]
    repeat' first
      | assumption
      | exact nodeFree_binaryAction _ _ _
      | exact nodeFree_prepareRight _ _ _ rhsGrow
      | exact nodeFree_pure _
      | exact nodeFree_throw _
      | exact nodeFree_lift _
      | apply nodeFree_bind
      | (intro)
      | split
  case' andThen lhs rhs =>
    have lhsGrow := nodeFree_expression ctx (depth+1) lhs
    have rhsGrow := nodeFree_expression ctx (depth+1) rhs
  case' orElse lhs rhs =>
    have lhsGrow := nodeFree_expression ctx (depth+1) lhs
    have rhsGrow := nodeFree_expression ctx (depth+1) rhs
  case' boolNot arg =>
    have argGrow := nodeFree_expression ctx (depth+1) arg
  case' cast width sign arg =>
    have argGrow := nodeFree_expression ctx (depth+1) arg
  case' inRange sign arg lo hi =>
    have argGrow := nodeFree_expression ctx (depth+1) arg
  all_goals rewrite [recipeExpression.eq_def]
  all_goals dsimp only
  all_goals repeat' first
    | contradiction
    | assumption
    | exact nodeFree_pure _
    | exact nodeFree_ins _
    | exact nodeFree_emit _
    | exact nodeFree_fresh
    | exact nodeFree_constant _ _
    | exact nodeFree_move _ _
    | exact nodeFree_slot _ _ _ _
    | exact nodeFree_normalize _ _
    | exact nodeFree_signed _ _ _
    | exact nodeFree_readHome _ _ _ _
    | exact nodeFree_bufferPart _ _ _ _
    | exact nodeFree_throw _
    | exact nodeFree_lift _
    | apply nodeFree_bind
    | (intro)
    | split

termination_by structural expr

theorem nodeFree_prepareArgument (ctx : S4Homes.Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) :
    NodeFree (recipePrepareArgument ctx callee param arg) := by
  cases param <;> cases arg <;> rewrite [recipePrepareArgument]
  all_goals try { dsimp only }
  all_goals repeat' first
    | contradiction
    | exact nodeFree_pure _
    | exact nodeFree_expression _ _ _
    | exact nodeFree_slot _ _ _ _
    | exact nodeFree_homePointer _ _ _
    | exact nodeFree_bufferPart _ _ _ _
    | exact nodeFree_throw _
    | exact nodeFree_lift _
    | apply nodeFree_forIn
    | apply nodeFree_bind
    | (intro)
    | split

theorem nodeFree_call (ctx : S4Homes.Context) (path : List Nat) (continuation : ControlPoint)
    (dst : List Name) (name : Name) (args : List CallArg) :
    NodeFree (recipeCall ctx path continuation dst name args) := by
  unfold recipeCall
  repeat' first
    | contradiction
    | exact nodeFree_pure _
    | exact nodeFree_emit _
    | exact nodeFree_fresh
    | exact nodeFree_mark _
    | exact nodeFree_modify _ (by intro s; rfl)
    | exact nodeFree_spill _ _
    | exact nodeFree_prepareArgument _ _ _ _
    | exact nodeFree_slot _ _ _ _
    | exact nodeFree_writeHome _ _ _ _
    | exact nodeFree_throw _
    | exact nodeFree_lift _
    | apply nodeFree_forIn
    | apply nodeFree_bind
    | (intro)
    | split


#print axioms nodeFree_expression
#print axioms nodeFree_call
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
