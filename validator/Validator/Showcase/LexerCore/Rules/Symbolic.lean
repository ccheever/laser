import Validator.Showcase.LexerCore.Rules.Locals

/-!
[inferred] Adapted from C1's in-progress generic rules (read 2026-10-25); local copy for later deduplication.
[inferred] A partial symbolic evaluator for expressions with known scalar locals.
It uses the IR's arithmetic operations verbatim. A successful result transfers
to any real frame whose known reads agree; missing reads never become axioms.
Descriptor lengths can be supplied separately, so callers can use this under
different buffer names and lengths.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — fixed-width expressions.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules
namespace Symbolic

abbrev Env := List (Name × Value)

def read (env : Env) (n : Name) : EvalM Value :=
  ((env.find? (·.1 == n)).map Prod.snd).toExcept "symbolic read not supplied"

def Agrees (f : Frame) (s : State) (env : Env) : Prop :=
  ∀ n v, read env n = .ok v → f.read s n = .ok v

def Sound (x y : EvalM α) : Prop := ∀ v, x = .ok v → y = .ok v

theorem Sound.refl (x : EvalM α) : Sound x x := fun _ h => h

theorem Sound.bind {x y : EvalM α} {k l : α → EvalM β}
    (hx : Sound x y) (hk : ∀ v, Sound (k v) (l v)) : Sound (x >>= k) (y >>= l) := by
  intro v h
  cases he : x with
  | error e => simp [he, Bind.bind, Except.bind] at h
  | ok u =>
    have hy := hx u he
    simpa only [he, hy, Bind.bind, Except.bind] using hk u v (by
      simpa only [he, Bind.bind, Except.bind] using h)

mutual
def eval (env : Env) (lengths : Name → EvalM Value) : Expr → EvalM Value
  | .local n => read env n
  | .lit v => pure v
  | .len n => lengths n
  | .unary op sign e => do evalUnary op sign (← eval env lengths e)
  | .binary op sign a b => do
    let x ← eval env lengths a
    let y ← eval env lengths b
    evalBinary op sign x y
  | .andThen a b => do
    if ← (← eval env lengths a).asBool then
      eval env lengths b >>= fun v => do pure (.bool (← v.asBool))
    else pure (.bool false)
  | .orElse a b => do
    if ← (← eval env lengths a).asBool then pure (.bool true)
    else eval env lengths b >>= fun v => do pure (.bool (← v.asBool))
  | .boolNot e => do pure (.bool (!(← (← eval env lengths e).asBool)))
  | .cast w sign e => do pure (.bits w (BitVec.ofInt w.bits (← (← eval env lengths e).asInt sign)))
  | .inRange sign e lo hi => do
    let x ← (← eval env lengths e).asInt sign
    pure (.bool (lo ≤ x && x ≤ hi))
  | .safe op sign a b lo hi => do
    let x ← eval env lengths a
    let y ← eval env lengths b
    pure (.bool (← safeResult op sign x y lo hi))
  | .lane op args => do evalLane op (← evalList env lengths args)
def evalList (env : Env) (lengths : Name → EvalM Value) : List Expr → EvalM (List Value)
  | [] => pure []
  | e :: es => do
    let x ← eval env lengths e
    let xs ← evalList env lengths es
    pure (x :: xs)
end

variable {f : Frame} {s : State} {env : Env} {lengths : Name → EvalM Value}

mutual
theorem eval_sound (agree : Agrees f s env)
    (lens : ∀ n, Sound (lengths n) (FragmentV1.eval f s (.len n))) (e : Expr) :
    Sound (eval env lengths e) (FragmentV1.eval f s e) := by
  cases e with
  | «local» n => exact agree n
  | lit v => exact .refl _
  | len n => exact lens n
  | unary op sign e =>
    exact (eval_sound agree lens e).bind (fun _ => .refl _)
  | binary op sign a b =>
    exact (eval_sound agree lens a).bind (fun _ =>
      (eval_sound agree lens b).bind (fun _ => .refl _))
  | andThen a b =>
    apply (eval_sound agree lens a).bind
    intro v
    apply (Sound.refl v.asBool).bind
    intro flag
    cases flag
    · exact .refl _
    · exact (eval_sound agree lens b).bind (fun _ => .refl _)
  | orElse a b =>
    apply (eval_sound agree lens a).bind
    intro v
    apply (Sound.refl v.asBool).bind
    intro flag
    cases flag
    · exact (eval_sound agree lens b).bind (fun _ => .refl _)
    · exact .refl _
  | boolNot e => exact (eval_sound agree lens e).bind (fun _ => .refl _)
  | cast w sign e => exact (eval_sound agree lens e).bind (fun _ => .refl _)
  | inRange sign e lo hi => exact (eval_sound agree lens e).bind (fun _ => .refl _)
  | safe op sign a b lo hi =>
    exact (eval_sound agree lens a).bind (fun _ =>
      (eval_sound agree lens b).bind (fun _ => .refl _))
  | lane op es => exact (evalList_sound agree lens es).bind (fun _ => .refl _)
theorem evalList_sound (agree : Agrees f s env)
    (lens : ∀ n, Sound (lengths n) (FragmentV1.eval f s (.len n))) (es : List Expr) :
    Sound (evalList env lengths es) (FragmentV1.evalList f s es) := by
  cases es with
  | nil => exact .refl _
  | cons e es =>
    exact (eval_sound agree lens e).bind (fun _ =>
      (evalList_sound agree lens es).bind (fun _ => .refl _))
end

def noLengths : Name → EvalM Value := fun _ => .error "symbolic length not supplied"

theorem noLengths_sound (f : Frame) (s : State) (n : Name) :
    Sound (noLengths n) (FragmentV1.eval f s (.len n)) := by
  intro v h; contradiction

theorem agrees_cons (h : Agrees f s env) (distinct : CellDistinct f)
    (bound : f.binding n = .ok b) : Agrees f (s.setCell b.cell v) ((n,v)::env) := by
  intro m w hw
  by_cases he : m = n
  · subst m
    simp [read, Option.toExcept] at hw
    subst w
    exact read_setCell_same bound
  · have hr : read env m = .ok w := by simpa [read, he, Ne.symm he] using hw
    rw [read_setCell_other distinct bound he]
    exact h m w hr

#print axioms eval_sound
end Symbolic
end Validator.Showcase.FragmentV1.Hoare.CoreRules
