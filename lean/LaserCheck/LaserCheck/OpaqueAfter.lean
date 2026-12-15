import LaserCheck.Semantics

namespace LaserCheck

-- @ref LLP 0038.001#opaque-results — an opaque result must be able to
-- represent every wrapped oracle value, including negative signed ones.
private theorem projectWrapped (t : ScalarTy) (x : Int) :
    wrapTy t (Int.ofNat (wrapUnsignedNat t (wrapTy t x))) = wrapTy t x := by
  cases t <;>
    simp [wrapTy, wrapUnsignedNat, ScalarTy.modulus, ScalarTy.maxVal, ScalarTy.isSigned] <;>
    omega

-- Matches opaque_after in witness_expr.rs. Preserve a trap and its site
-- exactly. Otherwise continue at the oracle position reached by inner.
theorem opaqueAfter (o : Oracle) (ρ : Env) (inner : CExpr) (t : ScalarTy) :
    evalExpr o ρ (.bin none .bor (.bin none .band inner (.lit 0 t) t) (.opaque t) t) =
      match evalExpr o ρ inner with
      | .trap site kind => .trap site kind
      | .ok _ next => evalExpr next ρ (.opaque t) := by
  have h : wrapUnsignedNat t 0 = 0 := by cases t <;> rfl
  have z : wrapTy t 0 = 0 := by cases t <;> rfl
  cases hi : evalExpr o ρ inner with
  | trap site kind => simp [evalExpr, hi]
  | ok v next =>
    simp [evalExpr, hi, h, z]
    exact projectWrapped t _

end LaserCheck
