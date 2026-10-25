import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.BuilderFrame

/-!
[observed] Adapted from `Simulation/Expressions/BuilderExpression.lean`; S3 remains unchanged.
[inferred] Structural builder framing, including both short-circuit arms and
inRange's local labels. The proof concerns construction only, not execution.
-- @ref LLP 0002.003#34-producers — extract exact recursive expression construction from arbitrary builder prefixes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

@[local simp] theorem builder_binop_beq (a b : BinOp) : (a == b) = decide (a = b) := by
  cases a <;> cases b <;> rfl
@[local simp] theorem builder_unop_beq (a b : UnOp) : (a == b) = decide (a = b) := by
  cases a <;> cases b <;> rfl

theorem Framed.expression (ctx : Context) (depth : Nat) (expr : Expr) :
    Framed (ExpressionProof.expression ctx depth expr) := by
  by_cases hd : depth ≥ 64
  · have he : ExpressionProof.expression ctx depth expr =
        MonadExcept.throw (.unsupported "expression nesting exceeds 64 temporaries") := by
      rw [ExpressionProof.expression.eq_def]
      simp only [hd, ite_true]
      rfl
    rw [he]
    exact Framed.throw _
  · cases expr with
    | «local» name =>
      rw [ExpressionProof.expression]
      simp only [hd, ite_false]
      exact (Framed.lift (contextHome ctx name)).bind (fun home => Framed.home ctx.frame home)
    | lit value =>
      cases value with
      | bool b =>
        rw [ExpressionProof.expression]
        simp only [hd, ite_false]
        exact Framed.constant 0 _
      | bits w bits =>
        rw [ExpressionProof.expression]
        simp only [hd, ite_false]
        exact Framed.constant 0 _
      | lane128 bits =>
        rw [ExpressionProof.expression]
        simp only [hd, ite_false]
        exact Framed.throw _
    | len name =>
      rw [ExpressionProof.expression]
      simp only [hd, ite_false]
      exact Framed.length ctx name
    | unary op sign arg =>
      rw [ExpressionProof.expression]
      simp only [hd, ite_false]
      apply (Framed.expression ctx (depth+1) arg).bind
      intro _
      apply (Framed.lift (Certificate.expressionType ctx arg)).bind
      intro ty
      cases op <;> simp only [builder_unop_beq, decide_true, decide_false, ite_true, ite_false]
      all_goals repeat' first
        | exact Framed.emit _
        | exact Framed.pure _
        | exact Framed.normalize _ _
        | exact Framed.signed _ _ _
        | apply Framed.bind
        | intro _
    | binary op sign lhs rhs =>
      cases op <;> rw [ExpressionProof.expression] <;>
        simp only [hd, ite_false, builder_binop_beq, decide_true, decide_false,
          Bool.false_or, Bool.true_or, Bool.or_false, ite_true, ite_false]
      all_goals first | (intro initial; rfl) | skip
      all_goals
        apply (Framed.expression ctx (depth+1) lhs).bind
        intro _
        apply (Framed.slot false 0 ctx.frame _).bind
        intro _
        apply (Framed.expression ctx (depth+1) rhs).bind
        intro _
        apply (Framed.of_actionCode _ _ (action_move 1 0)).bind
        intro _
        apply (Framed.slot true 0 ctx.frame _).bind
        intro _
        apply (Framed.lift (Certificate.expressionType ctx lhs)).bind
        intro ty
        repeat' first
          | exact Framed.emit _
          | exact Framed.pure _
          | exact Framed.normalize _ _
          | exact Framed.signed _ _ _
          | apply Framed.bind
          | intro _
          | apply Framed.ite
    | andThen lhs rhs
    | orElse lhs rhs =>
      all_goals
        rw [ExpressionProof.expression]
        simp only [hd, ite_false]
        apply Framed.fresh.bind
        intro label
        apply (Framed.expression ctx (depth+1) lhs).bind
        intro _
        apply (Framed.emit _).bind
        intro _
        apply (Framed.expression ctx (depth+1) rhs).bind
        intro _
        exact Framed.emit _
    | boolNot arg =>
      rw [ExpressionProof.expression]
      simp only [hd, ite_false]
      apply (Framed.expression ctx (depth+1) arg).bind
      intro _
      exact (Framed.constant 1 1).bind (fun _ => Framed.emit _)
    | cast width sign arg =>
      rw [ExpressionProof.expression]
      simp only [hd, ite_false]
      apply (Framed.expression ctx (depth+1) arg).bind
      intro _
      apply (Framed.lift (Certificate.expressionType ctx arg)).bind
      intro ty
      exact (Framed.signed 0 ty sign).bind (fun _ => Framed.normalize _ _)
    | inRange sign arg lo hi =>
      rw [ExpressionProof.expression]
      simp only [hd, ite_false]
      apply (Framed.expression ctx (depth+1) arg).bind
      intro _
      apply (Framed.lift (Certificate.expressionType ctx arg)).bind
      intro ty
      apply Framed.ite
      · exact Framed.constant 0 0
      · apply (Framed.signed 0 ty sign).bind
        intro _
        apply Framed.fresh.bind
        intro failed
        apply Framed.fresh.bind
        intro doneLabel
        repeat' first
          | exact Framed.emit _
          | exact Framed.pure _
          | exact Framed.constant 0 _
          | exact Framed.constant 1 _
          | apply Framed.bind
          | intro _
          | apply Framed.ite
    | safe op sign lhs rhs lo hi
    | lane op args =>
      all_goals
        rw [ExpressionProof.expression]
        simp only [hd, ite_false]
        exact Framed.throw _
termination_by structural expr

#print axioms Framed.expression
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
