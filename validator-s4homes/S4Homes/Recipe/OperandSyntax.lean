import S4Homes.Recipe.Contracts
import S4Homes.R3.ExpressionProof.BinaryTail

/-!
[inferred] These equations connect the actual configured expression builder
to the direct operand blocks. They retain both depth and unsupported checks.
-- @ref LLP 0002.003#34-producers — proof rows describe emitted recipes, not a separate optimizer model.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1 FragmentV1Alloc
open R3.ExpressionProof (binaryAction)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

private theorem accepted_op (op : BinOp) (hdiv : op ≠ .div) (hrem : op ≠ .rem) :
    (op == .div || op == .rem) = false := by
  cases op <;> first | rfl | contradiction

theorem binary_local (ctx : S4Homes.Context) (depth : Nat) (op : BinOp)
    (sign : Signedness) (lhs : Expr) (name : Name)
    (bound : depth+1 < 64) (atomic : ctx.options.atomicOperands = true)
    (hdiv : op ≠ .div) (hrem : op ≠ .rem) :
    recipeExpression ctx depth (.binary op sign lhs (.local name)) = (do
      recipeExpression ctx (depth+1) lhs
      readHome ctx.options ctx.frame (← contextHome ctx name) 1
      let ty ← S4Homes.expressionType ctx lhs
      binaryAction ty op sign) := by
  rw [recipeExpression.eq_def]
  simp only [show ¬ depth ≥ 64 by omega, show ¬ depth+1 ≥ 64 by omega,
    accepted_op op hdiv hrem, Bool.false_eq_true, ite_false, atomic, ite_true]
  cases op <;> rfl

theorem binary_bool (ctx : S4Homes.Context) (depth : Nat) (op : BinOp)
    (sign : Signedness) (lhs : Expr) (b : Bool)
    (bound : depth+1 < 64) (hdiv : op ≠ .div) (hrem : op ≠ .rem) :
    recipeExpression ctx depth (.binary op sign lhs (.lit (.bool b))) = (do
      recipeExpression ctx (depth+1) lhs
      constant 1 (if b then 1 else 0)
      let ty ← S4Homes.expressionType ctx lhs
      binaryAction ty op sign) := by
  rw [recipeExpression.eq_def]
  simp only [show ¬ depth ≥ 64 by omega, show ¬ depth+1 ≥ 64 by omega,
    accepted_op op hdiv hrem, Bool.false_eq_true, ite_false]
  cases op <;> rfl

theorem binary_bits (ctx : S4Homes.Context) (depth : Nat) (op : BinOp)
    (sign : Signedness) (lhs : Expr) (width : Width) (bits : BitVec width.bits)
    (bound : depth+1 < 64) (hdiv : op ≠ .div) (hrem : op ≠ .rem) :
    recipeExpression ctx depth (.binary op sign lhs (.lit (.bits width bits))) = (do
      recipeExpression ctx (depth+1) lhs
      constant 1 (bits.setWidth 64)
      let ty ← S4Homes.expressionType ctx lhs
      binaryAction ty op sign) := by
  rw [recipeExpression.eq_def]
  simp only [show ¬ depth ≥ 64 by omega, show ¬ depth+1 ≥ 64 by omega,
    accepted_op op hdiv hrem, Bool.false_eq_true, ite_false]
  cases op <;> rfl

theorem binary_length (ctx : S4Homes.Context) (depth : Nat) (op : BinOp)
    (sign : Signedness) (lhs : Expr) (name : Name)
    (bound : depth+1 < 64) (atomic : ctx.options.atomicOperands = true)
    (hdiv : op ≠ .div) (hrem : op ≠ .rem) :
    recipeExpression ctx depth (.binary op sign lhs (.len name)) = (do
      recipeExpression ctx (depth+1) lhs
      bufferPart ctx name true 1
      let ty ← S4Homes.expressionType ctx lhs
      binaryAction ty op sign) := by
  rw [recipeExpression.eq_def]
  simp only [show ¬ depth ≥ 64 by omega, show ¬ depth+1 ≥ 64 by omega,
    accepted_op op hdiv hrem, Bool.false_eq_true, ite_false, atomic, ite_true]
  cases op <;> rfl

theorem depth_rejected (ctx : S4Homes.Context) (depth : Nat) (expr : Expr)
    (bound : depth ≥ 64) : recipeExpression ctx depth expr =
      throw (.unsupported "expression nesting exceeds 64 temporaries") := by
  rw [recipeExpression.eq_def]
  simp only [bound, ite_true]
  rfl

#print axioms binary_local
#print axioms binary_bool
#print axioms binary_bits
#print axioms binary_length
#print axioms depth_rejected
end Validator.Lower.FragmentV1.S4Homes.Recipe
