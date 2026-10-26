import S4Shape.V2.Program
import Validator.Showcase.LexerCore.Rules.Symbolic

-- @ref LLP 0002.003#118-s4-the-route — replay successful frozen expressions through scanLocals' scalar substitutions.
namespace S4Shape.V2.ScanValues
open Validator Showcase.FragmentV1
open Hoare.CoreRules.Symbolic (Sound)
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- The scalar rewriter may erase a Boolean coercion. The forward implication
is sufficient on the frozen successful path and does not assume untyped terms
are equivalent on malformed executions. -/
private theorem bool_coercion_sound (x : EvalM Value) :
    Sound (x >>= fun v => do pure (.bool (← v.asBool))) x := by
  intro value success
  cases h : x with
  | error message => simp [h,Bind.bind,Except.bind] at success
  | ok v =>
    cases v <;> simp_all [Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

private theorem bool_if (flag : Bool) :
    (if flag = true then Except.ok (Value.bool true) else Except.ok (Value.bool false)) =
      (Except.ok (Value.bool flag) : EvalM Value) := by cases flag <;> rfl

private def foldAnd (a b : Expr) : Expr := match a,b with
  | .lit (.bool true), b => b
  | .lit (.bool false), _ => .lit (.bool false)
  | a, .lit (.bool true) => a
  | a,b => .andThen a b

private def foldOr (a b : Expr) : Expr := match a,b with
  | .lit (.bool false), b => b
  | .lit (.bool true), _ => .lit (.bool true)
  | a, .lit (.bool false) => a
  | a,b => .orElse a b

private theorem foldAnd_sound (f : Frame) (s : State) (a b : Expr) :
    Sound (eval f s (.andThen a b)) (eval f s (foldAnd a b)) := by
  unfold foldAnd
  split
  · simpa only [eval,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,ite_true,
      Bool.false_eq_true,ite_false,bool_if]
      using bool_coercion_sound (eval f s b)
  · exact Sound.refl _
  · simpa only [eval,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,ite_true,
      Bool.false_eq_true,ite_false,bool_if]
      using bool_coercion_sound (eval f s a)
  · exact Sound.refl _

private theorem foldOr_sound (f : Frame) (s : State) (a b : Expr) :
    Sound (eval f s (.orElse a b)) (eval f s (foldOr a b)) := by
  unfold foldOr
  split
  · simpa only [eval,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,ite_true,
      Bool.false_eq_true,ite_false,bool_if]
      using bool_coercion_sound (eval f s b)
  · exact Sound.refl _
  · simpa only [eval,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,ite_true,
      Bool.false_eq_true,ite_false,bool_if]
      using bool_coercion_sound (eval f s a)
  · exact Sound.refl _

private theorem subst_and (env : Rewrite.Env) (a b : Expr) :
    Rewrite.subst env (.andThen a b) = foldAnd (Rewrite.subst env a) (Rewrite.subst env b) := by
  simp only [Rewrite.subst,foldAnd]
  split <;> split <;> simp_all

private theorem subst_or (env : Rewrite.Env) (a b : Expr) :
    Rewrite.subst env (.orElse a b) = foldOr (Rewrite.subst env a) (Rewrite.subst env b) := by
  simp only [Rewrite.subst,foldOr]
  split <;> split <;> simp_all

theorem sound_trans {x y z : EvalM α} (first : Sound x y) (second : Sound y z) :
    Sound x z := fun value success => second value (first value success)

/-- Relates a frozen read to its replacement in a potentially different frame.
This accommodates removed locals, constant propagation and forwarded snapshots. -/
def SubstReads (f : Frame) (s : State) (g : Frame) (t : State) (env : Rewrite.Env) : Prop :=
  ∀ name, Sound (f.read s name)
    (eval g t ((env.lookup name).getD (.local name)))

/-- Buffer dependencies of an expression, separate from scalar dependencies. -/
def exprBuffers : Expr → List Name
  | .len name => [name]
  | .unary _ _ e | .boolNot e | .cast _ _ e | .inRange _ e .. => exprBuffers e
  | .binary _ _ a b | .andThen a b | .orElse a b | .safe _ _ a b .. => exprBuffers a ++ exprBuffers b
  | .lane _ es => es.flatMap exprBuffers
  | _ => []

/-- Only source reads actually mentioned by the expression must be related.
Forwarded expressions are evaluated completely by each replacement obligation. -/
def SubstReadsOn (f : Frame) (s : State) (g : Frame) (t : State) (env : Rewrite.Env)
    (names : List Name) : Prop :=
  ∀ name ∈ names, Sound (f.read s name) (eval g t ((env.lookup name).getD (.local name)))

def LengthsOn (f : Frame) (s : State) (g : Frame) (t : State) (names : List Name) : Prop :=
  ∀ name ∈ names, Sound (eval f s (.len name)) (eval g t (.len name))

mutual
theorem subst_eval_supported (f : Frame) (s : State) (g : Frame) (t : State)
    (env : Rewrite.Env) (e : Expr)
    (reads : SubstReadsOn f s g t env (Rewrite.exprNames e))
    (lengths : LengthsOn f s g t (exprBuffers e)) :
    Sound (eval f s e) (eval g t (Rewrite.subst env e)) := by
  cases e <;> simp only [subst_and,subst_or,Rewrite.subst]
  all_goals simp only [SubstReadsOn,LengthsOn,Rewrite.exprNames,exprBuffers] at reads lengths
  case «local» name => exact reads name (by simp)
  case lit v => exact .refl _
  case len name => exact lengths name (by simp)
  case unary op sign e =>
    exact (subst_eval_supported f s g t env e reads lengths).bind (fun _ => .refl _)
  case binary op sign a b =>
    exact (subst_eval_supported f s g t env a
      (fun n h => reads n (List.mem_append_left _ h))
      (fun n h => lengths n (List.mem_append_left _ h))).bind (fun _ =>
      (subst_eval_supported f s g t env b
        (fun n h => reads n (List.mem_append_right _ h))
        (fun n h => lengths n (List.mem_append_right _ h))).bind (fun _ => .refl _))
  case andThen a b =>
    have normal : Sound (eval f s (.andThen a b))
        (eval g t (.andThen (Rewrite.subst env a) (Rewrite.subst env b))) := by
      apply (subst_eval_supported f s g t env a
        (fun n h => reads n (List.mem_append_left _ h))
        (fun n h => lengths n (List.mem_append_left _ h))).bind
      intro v
      apply (Sound.refl v.asBool).bind
      intro flag
      cases flag
      · exact .refl _
      · exact (subst_eval_supported f s g t env b
          (fun n h => reads n (List.mem_append_right _ h))
          (fun n h => lengths n (List.mem_append_right _ h))).bind (fun _ => .refl _)
    exact sound_trans normal (foldAnd_sound g t (Rewrite.subst env a) (Rewrite.subst env b))
  case orElse a b =>
    have normal : Sound (eval f s (.orElse a b))
        (eval g t (.orElse (Rewrite.subst env a) (Rewrite.subst env b))) := by
      apply (subst_eval_supported f s g t env a
        (fun n h => reads n (List.mem_append_left _ h))
        (fun n h => lengths n (List.mem_append_left _ h))).bind
      intro v
      apply (Sound.refl v.asBool).bind
      intro flag
      cases flag
      · exact (subst_eval_supported f s g t env b
          (fun n h => reads n (List.mem_append_right _ h))
          (fun n h => lengths n (List.mem_append_right _ h))).bind (fun _ => .refl _)
      · exact .refl _
    exact sound_trans normal (foldOr_sound g t (Rewrite.subst env a) (Rewrite.subst env b))
  case boolNot e =>
    exact (subst_eval_supported f s g t env e reads lengths).bind (fun _ => .refl _)
  case cast w sign e =>
    exact (subst_eval_supported f s g t env e reads lengths).bind (fun _ => .refl _)
  case inRange sign e lo hi =>
    exact (subst_eval_supported f s g t env e reads lengths).bind (fun _ => .refl _)
  case safe op sign a b lo hi =>
    exact (subst_eval_supported f s g t env a
      (fun n h => reads n (List.mem_append_left _ h))
      (fun n h => lengths n (List.mem_append_left _ h))).bind (fun _ =>
      (subst_eval_supported f s g t env b
        (fun n h => reads n (List.mem_append_right _ h))
        (fun n h => lengths n (List.mem_append_right _ h))).bind (fun _ => .refl _))
  case lane op es =>
    exact (subst_evalList_supported f s g t env es reads lengths).bind (fun _ => .refl _)

theorem subst_evalList_supported (f : Frame) (s : State) (g : Frame) (t : State)
    (env : Rewrite.Env) (es : List Expr)
    (reads : SubstReadsOn f s g t env (es.flatMap Rewrite.exprNames))
    (lengths : LengthsOn f s g t (es.flatMap exprBuffers)) :
    Sound (evalList f s es) (evalList g t (es.map (Rewrite.subst env))) := by
  cases es with
  | nil => exact .refl _
  | cons e es =>
    simp only [SubstReadsOn,LengthsOn,List.flatMap_cons] at reads lengths
    exact (subst_eval_supported f s g t env e
      (fun n h => reads n (List.mem_append_left _ h))
      (fun n h => lengths n (List.mem_append_left _ h))).bind (fun _ =>
      (subst_evalList_supported f s g t env es
        (fun n h => reads n (List.mem_append_right _ h))
        (fun n h => lengths n (List.mem_append_right _ h))).bind (fun _ => .refl _))
end

theorem subst_eval_sound (f : Frame) (s : State) (g : Frame) (t : State)
    (env : Rewrite.Env) (reads : SubstReads f s g t env)
    (lengths : ∀ name, Sound (eval f s (.len name)) (eval g t (.len name))) (e : Expr) :
    Sound (eval f s e) (eval g t (Rewrite.subst env e)) :=
  subst_eval_supported f s g t env e (fun name _ => reads name) (fun name _ => lengths name)

theorem subst_evalList_sound (f : Frame) (s : State) (g : Frame) (t : State)
    (env : Rewrite.Env) (reads : SubstReads f s g t env)
    (lengths : ∀ name, Sound (eval f s (.len name)) (eval g t (.len name))) (es : List Expr) :
    Sound (evalList f s es) (evalList g t (es.map (Rewrite.subst env))) :=
  subst_evalList_supported f s g t env es (fun name _ => reads name) (fun name _ => lengths name)

theorem subst_evalBool_sound (f : Frame) (s : State) (g : Frame) (t : State)
    (env : Rewrite.Env) (reads : SubstReads f s g t env)
    (lengths : ∀ name, Sound (eval f s (.len name)) (eval g t (.len name))) (e : Expr) :
    Sound (evalBool f s e) (evalBool g t (Rewrite.subst env e)) :=
  (subst_eval_sound f s g t env reads lengths e).bind (fun _ => .refl _)

#print axioms subst_eval_supported
#print axioms subst_evalList_supported
#print axioms subst_eval_sound
#print axioms subst_evalList_sound
#print axioms subst_evalBool_sound
end S4Shape.V2.ScanValues
