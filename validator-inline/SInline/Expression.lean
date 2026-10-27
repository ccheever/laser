import SInline.Program
import Validator.Showcase.FragmentV1Rules.Symbolic

/-!
[inferred] Alpha conversion is proved on successful evaluations. Error strings
contain local names, so equality of failed evaluations would be too strong.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve exact fixed-width evaluation and short circuiting.
-/
namespace SInline.Alpha
open Validator Showcase Showcase.FragmentV1 Hoare.Symbolic

mutual
def expr (names buffers : Name → Name) : Expr → Expr
  | .local n => .local (names n)
  | .len n => .len (buffers n)
  | .unary op sign e => .unary op sign (expr names buffers e)
  | .binary op sign a b => .binary op sign (expr names buffers a) (expr names buffers b)
  | .andThen a b => .andThen (expr names buffers a) (expr names buffers b)
  | .orElse a b => .orElse (expr names buffers a) (expr names buffers b)
  | .boolNot e => .boolNot (expr names buffers e)
  | .cast w sign e => .cast w sign (expr names buffers e)
  | .inRange sign e lo hi => .inRange sign (expr names buffers e) lo hi
  | .safe op sign a b lo hi => .safe op sign (expr names buffers a) (expr names buffers b) lo hi
  | .lane op es => .lane op (exprs names buffers es)
  | e => e
def exprs (names buffers : Name → Name) : List Expr → List Expr
  | [] => []
  | e :: es => expr names buffers e :: exprs names buffers es
end

theorem exprs_eq_map (names buffers : Name → Name) (es : List Expr) :
    exprs names buffers es = es.map (expr names buffers) := by
  induction es with
  | nil => rfl
  | cons e es ih => simp only [exprs, List.map_cons, ih]

section
variable {f g : Frame} {s t : FragmentV1.State} {names buffers : Name → Name}
variable (reads : ∀ n, Sound (f.read s n) (g.read t (names n)))
variable (lengths : ∀ n, Sound (FragmentV1.eval f s (.len n))
  (FragmentV1.eval g t (.len (buffers n))))
include reads lengths

mutual
theorem eval_preserved (e : Expr) : Sound (FragmentV1.eval f s e)
    (FragmentV1.eval g t (expr names buffers e)) := by
  cases e with
  | «local» n => exact reads n
  | lit v => exact .refl _
  | len n => exact lengths n
  | unary op sign e => exact (eval_preserved e).bind (fun _ => .refl _)
  | binary op sign a b => exact (eval_preserved a).bind (fun _ => (eval_preserved b).bind (fun _ => .refl _))
  | andThen a b =>
    apply (eval_preserved a).bind
    intro v
    apply (Sound.refl v.asBool).bind
    intro flag
    cases flag
    · exact .refl _
    · exact (eval_preserved b).bind (fun _ => .refl _)
  | orElse a b =>
    apply (eval_preserved a).bind
    intro v
    apply (Sound.refl v.asBool).bind
    intro flag
    cases flag
    · exact (eval_preserved b).bind (fun _ => .refl _)
    · exact .refl _
  | boolNot e => exact (eval_preserved e).bind (fun _ => .refl _)
  | cast w sign e => exact (eval_preserved e).bind (fun _ => .refl _)
  | inRange sign e lo hi => exact (eval_preserved e).bind (fun _ => .refl _)
  | safe op sign a b lo hi => exact (eval_preserved a).bind (fun _ => (eval_preserved b).bind (fun _ => .refl _))
  | lane op es => exact (evalList_preserved es).bind (fun _ => .refl _)
theorem evalList_preserved (es : List Expr) : Sound (FragmentV1.evalList f s es)
    (FragmentV1.evalList g t (exprs names buffers es)) := by
  cases es with
  | nil => exact .refl _
  | cons e es => exact (eval_preserved e).bind (fun _ => (evalList_preserved es).bind (fun _ => .refl _))
end

theorem evalBool (e : Expr) : Sound (FragmentV1.evalBool f s e)
    (FragmentV1.evalBool g t (expr names buffers e)) :=
  (eval_preserved reads lengths e).bind (fun _ => .refl _)

end

#print axioms eval_preserved
#print axioms evalList_preserved
end SInline.Alpha
