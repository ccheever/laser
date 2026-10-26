import S4Homes.Recipe.OperandSyntax

/-!
[observed] The only new syntax in the transported inductions is the RHS
operand block. Factor it before applying metadata-preservation laws.
-- @ref LLP 0002.003#118-s4-the-route — isolate the changed operand syntax.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc
open R3.ExpressionProof (binaryAction)
set_option Elab.async false
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def operandAction (ctx : Context) (depth : Nat) (rhs : Expr) (fallback : Build Unit) : Build Unit := do
  match rhs with
  | .lit (.bool b) => constant 1 (if b then 1 else 0)
  | .lit (.bits _ b) => constant 1 (b.setWidth 64)
  | .local name =>
    if ctx.options.atomicOperands then readHome ctx.options ctx.frame (← contextHome ctx name) 1
    else
      slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
      fallback
      move 1 0
      slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)
  | .len buffer =>
    if ctx.options.atomicOperands then bufferPart ctx buffer true 1
    else
      slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
      fallback
      move 1 0
      slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)
  | _ =>
    slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
    fallback
    move 1 0
    slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)

theorem binary_recipe (ctx : Context) (depth : Nat) (op : BinOp)
    (sign : Signedness) (lhs rhs : Expr) :
    recipeExpression ctx depth (.binary op sign lhs rhs) = (do
      if depth ≥ 64 then throw (.unsupported "expression nesting exceeds 64 temporaries")
      if op == .div || op == .rem then throw (.unsupported "integer division/remainder")
      recipeExpression ctx (depth+1) lhs
      if depth+1 ≥ 64 then throw (.unsupported "expression nesting exceeds 64 temporaries")
      operandAction ctx depth rhs (recipeExpression ctx (depth+1) rhs)
      let ty ← S4Homes.expressionType ctx lhs
      binaryAction ty op sign) := by
  rw [recipeExpression.eq_def]
  by_cases h0 : depth ≥ 64 <;> by_cases h1 : depth+1 ≥ 64
  all_goals simp only [h0, h1, ite_true, ite_false]
  all_goals cases atomic : ctx.options.atomicOperands
  all_goals cases rhs
  all_goals try (cases ‹Value›)
  all_goals cases op
  all_goals simp only [operandAction, binaryAction, atomic, ite_true, Bool.false_eq_true,
    ite_false, bind_assoc]
  all_goals rfl

#print axioms binary_recipe
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
