import SInline.Expression

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — argument snapshots cannot read earlier cloned destinations.
namespace SInline.ReadSupport
open Validator Showcase.FragmentV1 Hoare.Symbolic

mutual
def used : Expr → List Name
  | .local n => [n]
  | .unary _ _ e | .boolNot e | .cast _ _ e | .inRange _ e .. => used e
  | .binary _ _ a b | .andThen a b | .orElse a b | .safe _ _ a b .. => used a ++ used b
  | .lane _ es => usedList es
  | _ => []
def usedList : List Expr → List Name
  | [] => []
  | e :: es => used e ++ usedList es
end

section
variable {f g : Frame} {s t : State}
variable (lengths : ∀ n, Sound (Showcase.FragmentV1.eval f s (.len n))
  (Showcase.FragmentV1.eval g t (.len n)))
include lengths

mutual
theorem eval (e : Expr)
    (reads : ∀ n ∈ used e, Sound (f.read s n) (g.read t n)) :
    Sound (Showcase.FragmentV1.eval f s e) (Showcase.FragmentV1.eval g t e) := by
  cases e with
  | «local» n => exact reads n (by simp [used])
  | lit v => exact .refl _
  | len n => exact lengths n
  | unary op sign e => exact (eval e reads).bind (fun _ => .refl _)
  | binary op sign a b =>
    exact (eval a (fun n h => reads n (List.mem_append_left _ h))).bind (fun _ =>
      (eval b (fun n h => reads n (List.mem_append_right _ h))).bind (fun _ => .refl _))
  | andThen a b =>
    apply (eval a (fun n h => reads n (List.mem_append_left _ h))).bind
    intro v
    apply (Sound.refl v.asBool).bind
    intro flag
    cases flag
    · exact .refl _
    · exact (eval b (fun n h => reads n (List.mem_append_right _ h))).bind (fun _ => .refl _)
  | orElse a b =>
    apply (eval a (fun n h => reads n (List.mem_append_left _ h))).bind
    intro v
    apply (Sound.refl v.asBool).bind
    intro flag
    cases flag
    · exact (eval b (fun n h => reads n (List.mem_append_right _ h))).bind (fun _ => .refl _)
    · exact .refl _
  | boolNot e => exact (eval e reads).bind (fun _ => .refl _)
  | cast w sign e => exact (eval e reads).bind (fun _ => .refl _)
  | inRange sign e lo hi => exact (eval e reads).bind (fun _ => .refl _)
  | safe op sign a b lo hi =>
    exact (eval a (fun n h => reads n (List.mem_append_left _ h))).bind (fun _ =>
      (eval b (fun n h => reads n (List.mem_append_right _ h))).bind (fun _ => .refl _))
  | lane op es => exact (evalList es reads).bind (fun _ => .refl _)
theorem evalList (es : List Expr)
    (reads : ∀ n ∈ usedList es, Sound (f.read s n) (g.read t n)) :
    Sound (Showcase.FragmentV1.evalList f s es) (Showcase.FragmentV1.evalList g t es) := by
  cases es with
  | nil => exact .refl _
  | cons e es =>
    exact (eval e (fun n h => reads n (List.mem_append_left _ h))).bind (fun _ =>
      (evalList es (fun n h => reads n (List.mem_append_right _ h))).bind (fun _ => .refl _))
end
end

#print axioms eval
end SInline.ReadSupport
