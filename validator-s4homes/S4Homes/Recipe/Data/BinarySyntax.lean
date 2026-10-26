import S4Homes.Recipe.OperandSyntax

/-!
[observed] Factor the actual binary emitter once, sharing its proved operator
suffix instead of expanding that suffix at every RHS constructor.
-- @ref LLP 0002.003#118-s4-the-route — transport expression writer laws through local operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open Showcase.FragmentV1 FragmentV1Alloc
open R3.ExpressionProof (binaryAction)
set_option Elab.async false
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def binaryOperand (ctx : Context) (depth : Nat) (rhs : Expr) : Build Unit :=
  match rhs with
  | .lit (.bool b) => constant 1 (if b then 1 else 0)
  | .lit (.bits _ b) => constant 1 (b.setWidth 64)
  | .local name =>
    if ctx.options.atomicOperands then do readHome ctx.options ctx.frame (← contextHome ctx name) 1
    else fallback
  | .len buffer =>
    if ctx.options.atomicOperands then bufferPart ctx buffer true 1
    else fallback
  | _ => fallback
where
  fallback : Build Unit := do
    slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
    recipeExpression ctx (depth+1) rhs
    move 1 0
    slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)

private theorem bind_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (next : α → Build β) :
    (if condition then yes else no) >>= next =
      if condition then yes >>= next else no >>= next := by split <;> rfl

theorem binary_factor (ctx : Context) (depth : Nat) (op : BinOp)
    (sign : Signedness) (lhs rhs : Expr) :
    recipeExpression ctx depth (.binary op sign lhs rhs) =
      if depth ≥ 64 then throw (.unsupported "expression nesting exceeds 64 temporaries")
      else if op == .div || op == .rem then throw (.unsupported "integer division/remainder")
      else (do
        recipeExpression ctx (depth+1) lhs
        if depth+1 ≥ 64 then throw (.unsupported "expression nesting exceeds 64 temporaries")
        binaryOperand ctx depth rhs
        let ty ← S4Homes.expressionType ctx lhs
        binaryAction ty op sign) := by
  rw [recipeExpression.eq_def]
  by_cases hd : depth ≥ 64
  · simp only [hd, ite_true]
    rfl
  · simp only [hd, ite_false]
    cases rhs with
    | lit value =>
      cases value <;> cases op <;>
        simp only [binaryOperand, binaryOperand.fallback, binaryAction, bind_assoc, bind_if]
      all_goals first | rfl | (split <;> rfl)
    | _ =>
      cases op <;>
        simp only [binaryOperand, binaryOperand.fallback, binaryAction, bind_assoc, bind_if]
      all_goals first | rfl | (split <;> rfl)

#print axioms binary_factor
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
