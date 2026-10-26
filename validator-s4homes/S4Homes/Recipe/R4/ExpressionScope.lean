import S4Homes.Recipe.R4.Modular
import S4Homes.R4.SyntaxExpressionScope

/-!
[observed] Ports the matching proved `S4Homes/R4/SyntaxExpressionScope.lean` row.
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

attribute [local irreducible] Internal StateT.bind StateT.pure StateT.lift recipeExpression

-- The wide branch erases recipe flags before using the incumbent home law.
theorem internal_readHome (allowed : List Label) (options : LoweringOptions)
    (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    Internal allowed (readHome options frame home dst) := by
  by_cases wide : options.wideHomes = true
  · rw [readHome_options options wide]
    exact R4.Syntax.internal_readHome _ _ _ _ _
  · exact R4.Syntax.internal_readHome _ _ _ _ _

theorem internal_binaryAction (allowed : List Label) (ty : Ty) (op : BinOp) (sign : Signedness) :
    Internal allowed (R3.ExpressionProof.binaryAction ty op sign) := by
  unfold R3.ExpressionProof.binaryAction
  repeat' first
    | exact internal_pure _ _
    | exact internal_ins _ _
    | exact internal_normalize _ _ _
    | exact internal_signed _ _ _ _
    | exact internal_throw _ _
    | apply internal_bind
    | (intro)
    | split

theorem internal_prepareRight (allowed : List Label) (ctx : S4Homes.Context) (depth : Nat) (rhs : Expr)
    (hr : Internal allowed (recipeExpression ctx (depth+1) rhs)) :
    Internal allowed (prepareRight ctx depth rhs) := by
  cases rhs
  case' lit value => cases value
  all_goals unfold prepareRight fallbackRight
  all_goals repeat' first
    | assumption
    | exact internal_pure _ _
    | exact internal_constant _ _ _
    | exact internal_move _ _ _
    | exact internal_slot _ _ _ _ _
    | exact internal_readHome _ _ _ _ _
    | exact internal_bufferPart _ _ _ _
    | exact internal_lift _ _
    | apply internal_bind
    | (intro)
    | split

theorem internal_short (allowed : List Label) (ctx : S4Homes.Context) (depth : Nat) (lhs rhs : Expr)
    (nonzero : Bool) (hl : ∀ allowed, Internal allowed (recipeExpression ctx depth lhs))
    (hr : ∀ allowed, Internal allowed (recipeExpression ctx depth rhs)) :
    Internal allowed (do
      let label ← freshLabel
      recipeExpression ctx depth lhs
      emit (.compareBranch .x64 nonzero 0 label)
      recipeExpression ctx depth rhs
      mark label) := by
  apply internal_bind _ _ _ (internal_fresh _)
  intro label
  have h := internal_scope allowed label
    (do recipeExpression ctx depth lhs
        emit (.compareBranch .x64 nonzero 0 label)
        recipeExpression ctx depth rhs) (pure ())
    (internal_bind _ _ _ (hl _) (fun _ =>
      internal_bind _ _ _ (internal_emit _ _ (by intro target ht; cases ht; simp [branchTarget]))
        (fun _ => hr _))) (internal_pure _ _)
  simpa only [bind_assoc,pure_bind,then_pure_unit] using h

set_option maxHeartbeats 1000000 in
theorem internal_expression (ctx : S4Homes.Context) (depth : Nat) (expr : Expr) (allowed : List Label) :
    Internal allowed (recipeExpression ctx depth expr) := by
  cases expr
  case' lit value => cases value
  case' unary op sign arg => have argScope := internal_expression ctx (depth+1) arg
  case binary op sign lhs rhs =>
    have lhsScope := internal_expression ctx (depth+1) lhs
    have rhsScope := internal_expression ctx (depth+1) rhs
    rw [binary_factor]
    repeat' first
      | exact lhsScope _
      | exact internal_binaryAction _ _ _ _
      | exact internal_prepareRight _ _ _ _ (rhsScope _)
      | exact internal_pure _ _
      | exact internal_throw _ _
      | exact internal_lift _ _
      | apply internal_bind
      | (intro)
      | split
  case' andThen lhs rhs =>
    have lhsScope := internal_expression ctx (depth+1) lhs
    have rhsScope := internal_expression ctx (depth+1) rhs
  case' orElse lhs rhs =>
    have lhsScope := internal_expression ctx (depth+1) lhs
    have rhsScope := internal_expression ctx (depth+1) rhs
  case' boolNot arg => have argScope := internal_expression ctx (depth+1) arg
  case' cast width sign arg => have argScope := internal_expression ctx (depth+1) arg
  case' inRange sign arg lo hi => have argScope := internal_expression ctx (depth+1) arg
  all_goals rewrite [recipeExpression.eq_def]
  all_goals dsimp only
  all_goals repeat' first
    | contradiction
    | exact argScope _
    | exact lhsScope _
    | exact rhsScope _
    | exact internal_short _ _ _ _ _ _ lhsScope rhsScope
    | exact internal_rangeTail _ _ _ _ _ _
    | exact internal_pure _ _
    | exact internal_ins _ _
    | exact internal_constant _ _ _
    | exact internal_move _ _ _
    | exact internal_slot _ _ _ _ _
    | exact internal_normalize _ _ _
    | exact internal_signed _ _ _ _
    | exact internal_readHome _ _ _ _ _
    | exact internal_bufferPart _ _ _ _
    | exact internal_throw _ _
    | exact internal_lift _ _
    | apply internal_bind
    | (intro)
    | split
termination_by structural expr

#print axioms internal_expression
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
