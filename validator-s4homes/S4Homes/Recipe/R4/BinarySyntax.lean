import S4Homes.Recipe.OperandSyntax
import S4Homes.Recipe.Transport

/-!
[observed] The operator tail is the proved R3 binaryAction (OperandSyntax).
[inferred] Factor RHS preparation before transporting the syntax inductions,
so their primitive framing laws do not expand every operator at every leaf.
-- @ref LLP 0002.003#118-s4-the-route — retain existing operand and operator recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open R3.ExpressionProof (binaryAction)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def fallbackRight (ctx : S4Homes.Context) (depth : Nat) (rhs : Expr) : Build Unit := do
  slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
  recipeExpression ctx (depth+1) rhs
  move 1 0
  slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)

def prepareRight (ctx : S4Homes.Context) (depth : Nat) (rhs : Expr) : Build Unit := do
  match rhs with
  | .lit (.bool b) => constant 1 (if b then 1 else 0)
  | .lit (.bits _ b) => constant 1 (b.setWidth 64)
  | .local name =>
    if ctx.options.atomicOperands then readHome ctx.options ctx.frame (← contextHome ctx name) 1
    else fallbackRight ctx depth rhs
  | .len name =>
    if ctx.options.atomicOperands then bufferPart ctx name true 1
    else fallbackRight ctx depth rhs
  | _ => fallbackRight ctx depth rhs

theorem binary_factor (ctx : S4Homes.Context) (depth : Nat) (op : BinOp)
    (sign : Signedness) (lhs rhs : Expr) :
    recipeExpression ctx depth (.binary op sign lhs rhs) = (do
      if depth ≥ 64 then throw (.unsupported "expression nesting exceeds 64 temporaries")
      if op == .div || op == .rem then throw (.unsupported "integer division/remainder")
      recipeExpression ctx (depth+1) lhs
      if depth+1 ≥ 64 then throw (.unsupported "expression nesting exceeds 64 temporaries")
      prepareRight ctx depth rhs
      let ty ← expressionType ctx lhs
      binaryAction ty op sign) := by
  rw [recipeExpression.eq_def]
  dsimp only
  cases rhs
  case' lit value => cases value
  all_goals cases atomic : ctx.options.atomicOperands <;> cases op <;>
    simp only [prepareRight, fallbackRight, binaryAction, atomic, Bool.false_eq_true, ite_true, ite_false, bind_assoc] <;> rfl

#print axioms binary_factor
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
