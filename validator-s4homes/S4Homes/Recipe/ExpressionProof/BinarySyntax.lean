import S4Homes.Recipe.ExpressionProof.Split
import S4Homes.Recipe.ExpressionProof.Operands
import S4Homes.Recipe.ExpressionProof.BuilderExpression

/-!
[observed] The view is kernel-equal to recipeExpression. Its successful binary
slices retain the old rejection boundary before selecting an atomic RHS.
-- @ref LLP 0002.003#118-s4-the-route — split the actual emitter without a legacy certificate.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc FragmentV1.Recipe
open R3 R3.ExpressionProof
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem binary_supported (image : Image) (ctx : Context) (depth start finish : Nat)
    (op : BinOp) (sign : Signedness) (lhs rhs : Expr)
    (hs : Slice image ctx depth (.binary op sign lhs rhs) start finish) :
    depth < 64 ∧ (op == .div || op == .rem) = false ∧ depth+1 < 64 := by
  have hdepth := depth_bound image ctx depth (.binary op sign lhs rhs) start finish hs
  have hnot : (op == .div || op == .rem) = false := by
    apply Bool.eq_false_iff.mpr
    intro hbad
    obtain ⟨fresh, output, _, _, _, hb, _⟩ := hs
    have fail : expression ctx depth (.binary op sign lhs rhs) =
        throw (.unsupported "integer division/remainder") := by
      rw [expression.eq_def]
      simp only [show ¬ depth ≥ 64 by omega, ite_false, hbad, ite_true]
      rfl
    rw [fail] at hb
    cases hb
  refine ⟨hdepth, hnot, ?_⟩
  by_cases hbound : depth+1 < 64
  · exact hbound
  have hbad : depth+1 ≥ 64 := by omega
  obtain ⟨fresh, output, _, _, _, hb, _⟩ := hs
  rw [expression.eq_def] at hb
  simp only [show ¬ depth ≥ 64 by omega, ite_false, hnot, Bool.false_eq_true,
    show depth+1 ≥ 64 by omega, ite_true] at hb
  change (do let _ ← (expression ctx (depth+1) lhs).run {fresh}
             (Except.error (.unsupported "expression nesting exceeds 64 temporaries") :
               LowerM (Unit × BuildState))) = .ok ((), output) at hb
  cases he : (expression ctx (depth+1) lhs).run {fresh} <;> simp [he, bind, Except.bind] at hb

def fallbackOperand (ctx : Context) (depth : Nat) (rhs : Expr) : Build Unit := do
  slot false 0 ctx.frame ctx.frame.temporaries[depth]!
  expression ctx (depth+1) rhs
  move 1 0
  slot true 0 ctx.frame ctx.frame.temporaries[depth]!

theorem binary_equation (ctx : Context) (depth : Nat) (op : BinOp) (sign : Signedness)
    (lhs rhs : Expr) (bound : depth+1 < 64)
    (supported : (op == .div || op == .rem) = false) :
    expression ctx depth (.binary op sign lhs rhs) = (do
      expression ctx (depth+1) lhs
      if Atomic rhs then operand ctx rhs else fallbackOperand ctx depth rhs
      let ty ← Certificate.expressionType ctx lhs
      binaryAction ty op sign) := by
  rw [expression.eq_def]
  simp only [show ¬ depth ≥ 64 by omega, show ¬ depth+1 ≥ 64 by omega,
    supported, Bool.false_eq_true, ite_false]
  cases rhs
  case lit value =>
    cases value <;> simp only [Atomic, operand, fallbackOperand, Bool.false_eq_true,
      ite_true, ite_false, bind_assoc] <;> cases op <;> rfl
  all_goals simp only [Atomic, operand, fallbackOperand, Bool.false_eq_true,
    ite_true, ite_false, bind_assoc]
  all_goals cases op <;> rfl

#print axioms binary_supported
#print axioms binary_equation
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
