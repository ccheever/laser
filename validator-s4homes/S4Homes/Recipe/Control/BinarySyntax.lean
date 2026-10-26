import S4Homes.Recipe.OperandSyntax

/-!
[observed] Factor the actual binary emitter so syntax proofs visit the operand
match and the unchanged operator suffix once, independently.
-- @ref LLP 0002.003#118-s4-the-route — reuse the closed operand equations and binaryAction.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Control
open Showcase.FragmentV1 FragmentV1Alloc
open R3.ExpressionProof (binaryAction)
set_option Elab.async false
set_option maxHeartbeats 2000000
attribute [local irreducible] recipeExpression
set_option backward.isDefEq.respectTransparency false

/-- The fallback is the incumbent spill/evaluate/move/reload sequence. -/
def binaryOperand (ctx : S4Homes.Context) (depth : Nat) (rhs : Expr) : Build Unit := do
  match rhs with
  | .lit (.bool b) => constant 1 (if b then 1 else 0)
  | .lit (.bits _ b) => constant 1 (b.setWidth 64)
  | .local name =>
    if ctx.options.atomicOperands then readHome ctx.options ctx.frame (← contextHome ctx name) 1
    else
      slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
      recipeExpression ctx (depth+1) rhs
      move 1 0
      slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)
  | .len buffer =>
    if ctx.options.atomicOperands then bufferPart ctx buffer true 1
    else
      slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
      recipeExpression ctx (depth+1) rhs
      move 1 0
      slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)
  | _ =>
    slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
    recipeExpression ctx (depth+1) rhs
    move 1 0
    slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)

private theorem bind_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (next : α → Build β) :
    (if condition then yes else no) >>= next =
      if condition then yes >>= next else no >>= next := by split <;> rfl

theorem binary_recipe (ctx : S4Homes.Context) (depth : Nat) (op : BinOp)
    (sign : Signedness) (lhs rhs : Expr) :
    recipeExpression ctx depth (.binary op sign lhs rhs) = (do
      if depth ≥ 64 then throw (.unsupported "expression nesting exceeds 64 temporaries")
      if op == .div || op == .rem then throw (.unsupported "integer division/remainder")
      recipeExpression ctx (depth+1) lhs
      if depth+1 ≥ 64 then throw (.unsupported "expression nesting exceeds 64 temporaries")
      binaryOperand ctx depth rhs
      let ty ← S4Homes.expressionType ctx lhs
      binaryAction ty op sign) := by
  rw [recipeExpression.eq_def]
  cases rhs <;> simp only [binaryOperand, binaryAction, bind_assoc, bind_if] <;> try rfl
  all_goals try { rename_i value; cases value <;> simp only [binaryOperand, binaryAction, bind_assoc, bind_if] <;> rfl }

#print axioms binary_recipe
end Validator.Lower.FragmentV1.S4Homes.Recipe.Control
