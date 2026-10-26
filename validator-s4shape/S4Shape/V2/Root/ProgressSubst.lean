import S4Shape.V2.Program
import Validator.Showcase.LexerCore.Rules.Symbolic

/-!
[inferred] Successful pure expression evaluation survives the substitution
used by both root cleanup passes. The direction matters: deleting a Boolean
coercion need not preserve errors from an ill-typed expression.
-- @ref LLP 0002.003#118-s4-the-route — prove the optimizer's actual scalar substitution rather than normalize a whole root.
-/
namespace S4Shape.V2.RootProgress.PureReplay
open Validator Showcase.FragmentV1
open Showcase.FragmentV1.Hoare.CoreRules.Symbolic (Sound)
set_option backward.isDefEq.respectTransparency false

theorem Sound.trans (first : Sound x y) (second : Sound y z) : Sound x z :=
  fun v h => second v (first v h)

private theorem normalize_bool (x : EvalM Value) :
    Sound (x >>= fun v => do pure (.bool (← v.asBool))) x := by
  intro v h
  cases hx : x with
  | error message => simp [hx,Bind.bind,Except.bind] at h
  | ok value =>
    cases value <;> simp_all [Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

private theorem and_true (x : EvalM Value) :
    Sound (x >>= fun v => do if ← v.asBool then pure (.bool true) else pure (.bool false)) x := by
  intro v h
  cases hx : x with
  | error message => simp [hx,Bind.bind,Except.bind] at h
  | ok value =>
    cases value <;> simp_all [Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]
    rename_i flag
    cases flag <;> simp_all

def smartAnd (a b : Expr) : Expr := match a,b with
  | .lit (.bool true),b => b
  | .lit (.bool false),_ => .lit (.bool false)
  | a,.lit (.bool true) => a
  | a,b => .andThen a b

def smartOr (a b : Expr) : Expr := match a,b with
  | .lit (.bool false),b => b
  | .lit (.bool true),_ => .lit (.bool true)
  | a,.lit (.bool false) => a
  | a,b => .orElse a b

theorem eval_smartAnd (f : Frame) (s : State) (a b : Expr) :
    Sound (eval f s (.andThen a b)) (eval f s (smartAnd a b)) := by
  unfold smartAnd
  split
  · simpa only [eval,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,↓reduceIte] using normalize_bool (eval f s b)
  · exact .refl _
  · simpa only [eval,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure] using and_true (eval f s a)
  · exact .refl _

theorem eval_smartOr (f : Frame) (s : State) (a b : Expr) :
    Sound (eval f s (.orElse a b)) (eval f s (smartOr a b)) := by
  unfold smartOr
  split
  · simpa only [eval,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.false_eq_true,↓reduceIte] using normalize_bool (eval f s b)
  · exact .refl _
  · simpa only [eval,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure] using and_true (eval f s a)
  · exact .refl _

/-- This describes only current scalar reads, including a forwarded symbolic
expression. It contains no execution, termination or resource hypothesis. -/
def SubstReads (env : Rewrite.Env) (f : Frame) (s : State) (g : Frame) (t : State) : Prop :=
  ∀ name, Sound (f.read s name) (eval g t ((env.lookup name).getD (.local name)))

mutual
theorem subst_eval (env : Rewrite.Env) (f : Frame) (s : State) (g : Frame) (t : State)
    (reads : SubstReads env f s g t)
    (lengths : ∀ name, Sound (eval f s (.len name)) (eval g t (.len name))) (e : Expr) :
    Sound (eval f s e) (eval g t (Rewrite.subst env e)) := by
  cases e with
  | «local» name => simpa only [Rewrite.subst,eval] using reads name
  | lit value => simp only [Rewrite.subst,eval]; exact .refl _
  | len name => simpa only [Rewrite.subst] using lengths name
  | unary op sign e =>
    simp only [Rewrite.subst,eval]
    exact (subst_eval env f s g t reads lengths e).bind (fun _ => .refl _)
  | binary op sign a b =>
    simp only [Rewrite.subst,eval]
    exact (subst_eval env f s g t reads lengths a).bind (fun _ =>
      (subst_eval env f s g t reads lengths b).bind (fun _ => .refl _))
  | andThen a b =>
    simp only [Rewrite.subst]
    have sound : Sound (eval f s (.andThen a b))
        (eval g t (.andThen (Rewrite.subst env a) (Rewrite.subst env b))) := by
      apply (subst_eval env f s g t reads lengths a).bind
      intro value
      apply (Sound.refl value.asBool).bind
      intro flag
      cases flag
      · exact .refl _
      · exact (subst_eval env f s g t reads lengths b).bind (fun _ => .refl _)
    exact Sound.trans sound (eval_smartAnd g t (Rewrite.subst env a) (Rewrite.subst env b))
  | orElse a b =>
    simp only [Rewrite.subst]
    have sound : Sound (eval f s (.orElse a b))
        (eval g t (.orElse (Rewrite.subst env a) (Rewrite.subst env b))) := by
      apply (subst_eval env f s g t reads lengths a).bind
      intro value
      apply (Sound.refl value.asBool).bind
      intro flag
      cases flag
      · exact (subst_eval env f s g t reads lengths b).bind (fun _ => .refl _)
      · exact .refl _
    exact Sound.trans sound (eval_smartOr g t (Rewrite.subst env a) (Rewrite.subst env b))
  | boolNot e =>
    simp only [Rewrite.subst,eval]
    exact (subst_eval env f s g t reads lengths e).bind (fun _ => .refl _)
  | cast width sign e =>
    simp only [Rewrite.subst,eval]
    exact (subst_eval env f s g t reads lengths e).bind (fun _ => .refl _)
  | inRange sign e lo hi =>
    simp only [Rewrite.subst,eval]
    exact (subst_eval env f s g t reads lengths e).bind (fun _ => .refl _)
  | safe op sign a b lo hi =>
    simp only [Rewrite.subst,eval]
    exact (subst_eval env f s g t reads lengths a).bind (fun _ =>
      (subst_eval env f s g t reads lengths b).bind (fun _ => .refl _))
  | lane op es =>
    simp only [Rewrite.subst,eval]
    exact (subst_evalList env f s g t reads lengths es).bind (fun _ => .refl _)
theorem subst_evalList (env : Rewrite.Env) (f : Frame) (s : State) (g : Frame) (t : State)
    (reads : SubstReads env f s g t)
    (lengths : ∀ name, Sound (eval f s (.len name)) (eval g t (.len name))) (es : List Expr) :
    Sound (evalList f s es) (evalList g t (es.map (Rewrite.subst env))) := by
  cases es with
  | nil => exact .refl _
  | cons e es =>
    exact (subst_eval env f s g t reads lengths e).bind (fun _ =>
      (subst_evalList env f s g t reads lengths es).bind (fun _ => .refl _))
end

theorem subst_evalBool (env : Rewrite.Env) (f : Frame) (s : State) (g : Frame) (t : State)
    (reads : SubstReads env f s g t)
    (lengths : ∀ name, Sound (eval f s (.len name)) (eval g t (.len name))) (e : Expr) :
    Sound (evalBool f s e) (evalBool g t (Rewrite.subst env e)) :=
  (subst_eval env f s g t reads lengths e).bind (fun _ => .refl _)

#print axioms subst_eval
#print axioms subst_evalList
end S4Shape.V2.RootProgress.PureReplay
