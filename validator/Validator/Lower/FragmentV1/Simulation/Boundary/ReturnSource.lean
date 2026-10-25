import Validator.Lower.FragmentV1.Simulation.Boundary.Observation

/-!
[inferred] An observable return evaluates exactly three expressions in the
unchanged source frame and state. The empty caller stack and saved-link
invariant identify the current function as the public root.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — expose the exact expression obligations at terminal completion.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1
set_option Elab.async false

theorem evalList_length (frame : Frame) (state : State) (es : List Expr) (values : List Value)
    (h : evalList frame state es = .ok values) : es.length = values.length := by
  induction es generalizing values with
  | nil => have he : values = [] := by simpa [evalList,pure,Except.pure] using h.symm
           simp [he]
  | cons e es ih =>
    cases he : Showcase.FragmentV1.eval frame state e with
    | error message => simp [evalList,he,bind,Except.bind] at h
    | ok value =>
      cases hs : evalList frame state es with
      | error message => simp [evalList,he,hs,bind,Except.bind] at h
      | ok rest =>
        have hvs : value::rest = values := by simpa [evalList,he,hs,bind,Except.bind,pure,Except.pure] using h
        subst values
        simp only [List.length_cons,ih rest hs]

theorem evalList_cons (frame : Frame) (state : State) (e : Expr) (es : List Expr)
    (value : Value) (values : List Value)
    (h : evalList frame state (e::es) = .ok (value::values)) :
    Showcase.FragmentV1.eval frame state e = .ok value ∧ evalList frame state es = .ok values := by
  cases he : Showcase.FragmentV1.eval frame state e with
  | error message => simp [evalList,he,bind,Except.bind] at h
  | ok actual =>
    cases hs : evalList frame state es with
    | error message => simp [evalList,he,hs,bind,Except.bind] at h
    | ok rest =>
      have same : actual = value ∧ rest = values := by
        simpa [evalList,he,hs,bind,Except.bind,pure,Except.pure] using h
      obtain ⟨rfl,rfl⟩ := same
      exact ⟨rfl,rfl⟩

theorem evalList_three (frame : Frame) (state : State) (es : List Expr) (a b c : Value)
    (h : evalList frame state es = .ok [a,b,c]) :
    ∃ ea eb ec, es = [ea,eb,ec] ∧ Showcase.FragmentV1.eval frame state ea = .ok a ∧
      Showcase.FragmentV1.eval frame state eb = .ok b ∧ Showcase.FragmentV1.eval frame state ec = .ok c := by
  have hl : es.length = 3 := evalList_length frame state es [a,b,c] h
  have he := List.eq_getElem_of_length_eq_three es hl
  generalize eaDef : es[0]'(hl ▸ by decide) = ea at he
  generalize ebDef : es[1]'(hl ▸ by decide) = eb at he
  generalize ecDef : es[2]'(hl ▸ by decide) = ec at he
  rw [he] at h
  obtain ⟨ha,ht⟩ := evalList_cons frame state ea [eb,ec] a [b,c] h
  obtain ⟨hb,ht'⟩ := evalList_cons frame state eb [ec] b [c] ht
  obtain ⟨hc,_⟩ := evalList_cons frame state ec [] c [] ht'
  exact ⟨ea,eb,ec,he,ha,hb,hc⟩

theorem terminal_root (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (h : StateRel p image a ir s) (hc : ir.callers = []) :
    ir.frame.function = p.entry.function := by
  have saved := h.savedLinks
  simp only [hc,List.map_nil,SavedLinkRel] at saved
  exact saved.1

#print axioms evalList_three
#print axioms terminal_root
end Validator.Lower.FragmentV1.Simulation.Boundary
