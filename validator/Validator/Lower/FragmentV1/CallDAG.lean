import Validator.Lower.FragmentV1.Interface

/-!
[inferred] Extract a well-founded call-induction witness from the executable
IR DAG check. All structural calls, including prep and dead branches, remain
in the witness. No machine or source execution theorem is assumed.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — finite call DAG induction.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Calls

private def each (f : α → Except ε Unit) (xs : List α) : Except ε PUnit :=
  forIn xs ⟨⟩ fun x _ => do
    f x
    pure (.yield ⟨⟩)

private theorem each_member (f : α → Except ε Unit) (xs : List α)
    (h : each f xs = .ok ⟨⟩) : ∀ x ∈ xs, f x = .ok () := by
  induction xs with
  | nil => simp
  | cons head tail ih =>
    cases hh : f head with
    | error e => simp [each, hh, bind, Except.bind, pure, Except.pure] at h
    | ok u =>
      cases u
      have ht : each f tail = .ok ⟨⟩ := by
        simpa [each, hh, bind, Except.bind, pure, Except.pure] using h
      intro x hx
      rcases List.mem_cons.mp hx with rfl | hx
      · exact hh
      · exact ih ht x hx

/-- A finite height witness retains the full function lookup and call closure. -/
def DAG (p : Program) : Nat → Name → Prop
  | 0, _ => False
  | n+1, name => ∃ fn, p.function name = .ok fn ∧ ∀ callee ∈ calls fn.body, DAG p n callee

theorem children (p : Program) (fuel : Nat) (path : List Name) (name : Name)
    (h : checkDAG p (fuel+1) path name = .ok ()) :
    ∃ fn, p.function name = .ok fn ∧
      ∀ callee ∈ calls fn.body, checkDAG p fuel (name::path) callee = .ok () := by
  cases hc : path.contains name with
  | true =>
    simp only [checkDAG, hc, ↓reduceIte] at h
    change (Except.error "static recursive call graph" : Except String Unit) = .ok () at h
    contradiction
  | false =>
    cases hf : p.function name with
    | error e =>
      simp only [checkDAG, hc, ↓reduceIte, hf] at h
      change (Except.error e : Except String Unit) = .ok () at h
      contradiction
    | ok fn =>
      have he : each (fun callee => checkDAG p fuel (name::path) callee) (calls fn.body) = .ok ⟨⟩ := by
        have hh := h
        simp only [checkDAG, hc, Bool.false_eq_true, ite_false, hf,
          bind, Except.bind, pure, Except.pure] at hh
        change (do
          each (fun callee => checkDAG p fuel (name::path) callee) (calls fn.body)
          Except.ok ()) = Except.ok () at hh
        cases hh' : each (fun callee => checkDAG p fuel (name::path) callee) (calls fn.body) with
        | error e => simp [hh', bind, Except.bind] at hh
        | ok u => cases u; rfl
      exact ⟨fn, rfl, each_member _ _ he⟩

theorem checkDAG_sound (p : Program) (fuel : Nat) (path : List Name) (name : Name)
    (h : checkDAG p fuel path name = .ok ()) : DAG p fuel name := by
  induction fuel generalizing path name with
  | zero => simp [checkDAG] at h
  | succ fuel ih =>
    obtain ⟨fn, hf, hc⟩ := children p fuel path name h
    exact ⟨fn, hf, fun callee hm => ih (name::path) callee (hc callee hm)⟩

/-- Callee summaries are available only at strictly smaller DAG height. -/
theorem induction_on (p : Program) (P : Name → Prop)
    (step_ : ∀ name fn, p.function name = .ok fn →
      (∀ callee ∈ calls fn.body, P callee) → P name)
    (fuel : Nat) (name : Name) (h : DAG p fuel name) : P name := by
  induction fuel generalizing name with
  | zero => exact False.elim h
  | succ fuel ih =>
    obtain ⟨fn, hf, hc⟩ := h
    exact step_ name fn hf (fun callee hm => ih callee (hc callee hm))

#print axioms children
#print axioms checkDAG_sound
#print axioms induction_on
end Calls
end Validator.Lower.FragmentV1
