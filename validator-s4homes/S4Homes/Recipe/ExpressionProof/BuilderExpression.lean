import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.BuilderFrame
import S4Homes.Recipe.HomeOperand

/-!
[observed] Syntax/static port of `S4Homes/R3/ExpressionProof/BuilderExpression.lean`.
The nozeroWide arithmetic and representation lemmas are reused unchanged.
[inferred] Structural builder framing, including both short-circuit arms and
inRange's local labels. The proof concerns construction only, not execution.
-- @ref LLP 0002.003#34-producers — extract exact recursive expression construction from arbitrary builder prefixes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open R3 R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc FragmentV1.Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

@[local simp] theorem builder_binop_beq (a b : BinOp) : (a == b) = decide (a = b) := by
  cases a <;> cases b <;> rfl
@[local simp] theorem builder_unop_beq (a b : UnOp) : (a == b) = decide (a = b) := by
  cases a <;> cases b <;> rfl

theorem framed_length_one (ctx : Context) (buffer : Name) :
    Framed (bufferPart ctx buffer true 1) := by
  by_cases hp : (buffer == ctx.program.entry.frameArea) = true
  · intro initial
    simp only [bufferPart, hp, ite_true]
    rfl
  · cases he : ctx.program.constants.find? (·.name == buffer) with
    | some pool =>
      simp only [bufferPart, hp, ite_false, he]
      exact Framed.constant 1 _
    | none =>
      simp only [bufferPart, hp, ite_false, he]
      exact (Framed.lift (descriptor ctx.frame buffer)).bind
        (fun d => Framed.slot true 1 ctx.frame d.lengthOffset)

private theorem framed_binary (ty : Ty) (op : BinOp) (sign : Signedness) :
    Framed (binaryAction ty op sign) := by
  cases op <;> simp only [binaryAction, builder_binop_beq, decide_true, decide_false,
    Bool.false_or, Bool.true_or, ite_true, ite_false]
  all_goals repeat' first
    | exact Framed.emit _
    | exact Framed.pure _
    | exact Framed.normalize _ _
    | exact Framed.signed _ _ _
    | exact Framed.throw _
    | apply Framed.bind
    | intro _
    | apply Framed.ite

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
      let fallback : Build Unit := do
        slot false 0 ctx.frame ctx.frame.temporaries[depth]!
        ExpressionProof.expression ctx (depth+1) rhs
        move 1 0
        slot true 0 ctx.frame ctx.frame.temporaries[depth]!
      have hf : Framed fallback :=
        (Framed.slot false 0 ctx.frame _).bind (fun _ =>
        (Framed.expression ctx (depth+1) rhs).bind (fun _ =>
        (Framed.of_actionCode _ _ (R3.action_move 1 0)).bind (fun _ => Framed.slot true 0 ctx.frame _)))
      let prepare : Build Unit := match rhs with
        | .lit (.bool b) => constant 1 (if b then 1 else 0)
        | .lit (.bits _ bits) => constant 1 (bits.setWidth 64)
        | .local name => do readHome nozeroWide ctx.frame (← contextHome ctx name) 1
        | .len name => bufferPart ctx name true 1
        | _ => fallback
      have hp : Framed prepare := by
        cases rhs with
        | «local» name => exact (Framed.lift (contextHome ctx name)).bind (fun home =>
            Framed.of_actionCode _ _ (Recipe.homeOperand_recipe ctx.frame home))
        | len name => exact framed_length_one ctx name
        | lit value =>
          cases value with
          | bool b => exact Framed.constant 1 _
          | bits w bits => exact Framed.constant 1 _
          | lane128 bits => exact hf
        | _ => exact hf
      have he : ExpressionProof.expression ctx depth (.binary op sign lhs rhs) =
          (if op == .div || op == .rem then throw (.unsupported "integer division/remainder") else do
            ExpressionProof.expression ctx (depth+1) lhs
            if depth+1 ≥ 64 then throw (.unsupported "expression nesting exceeds 64 temporaries") else do
              prepare
              let ty ← Certificate.expressionType ctx lhs
              binaryAction ty op sign) := by
        rw [ExpressionProof.expression.eq_def]
        simp only [hd, ite_false]
        cases op <;> simp only [builder_binop_beq, decide_true, decide_false,
          Bool.false_or, Bool.true_or, ite_true, ite_false]
        all_goals try rfl
        all_goals by_cases hchild : depth+1 ≥ 64
        all_goals simp only [hchild, ite_true, ite_false]
        all_goals try rfl
        all_goals cases rhs <;> simp only [prepare, fallback, bind_assoc] <;> try rfl
        all_goals rename_i literal; cases literal <;> simp only [prepare, fallback, bind_assoc] <;> rfl
      rw [he]
      apply Framed.ite
      · exact Framed.throw _
      · apply (Framed.expression ctx (depth+1) lhs).bind
        intro _
        apply Framed.ite
        · exact Framed.throw _
        · exact hp.bind (fun _ => (Framed.lift (Certificate.expressionType ctx lhs)).bind
            (fun ty => framed_binary ty op sign))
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
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
