import Validator.Lower.FragmentV1.Simulation.Frames.Split

/-!
[inferred] A suspended call's complete tail has a structural source node.
This is only source syntax; locating and reaching its encoded node remains
a separate obligation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain the entire caller continuation when popping a frame.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

private theorem statement_root (stmt : Stmt) (path : List Nat) (tail : List ControlPoint) :
    (⟨path, .statement stmt, tail⟩ : ControlContext.Node) ∈ ControlContext.statement path tail stmt := by
  cases stmt <;> simp [ControlContext.statement]

private theorem call_tail (stmt : Stmt) (path : List Nat) (tail : List ControlPoint)
    (source : ControlContext.Node) (member : source ∈ ControlContext.statement path tail stmt)
    (destinations : List Name) (callee : Name) (args : List CallArg) (location : Site)
    (call : source.source = .statement (.call destinations callee args location)) :
    source.tail = tail ∨ ∃ target ∈ ControlContext.statement path tail stmt,
      target.source ≠ .endFunction ∧ source.tail = target.source :: target.tail := by
  induction stmt generalizing path tail with
  | seq first second firstIH secondIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append] at member
    rcases member with rfl | hfirst | hsecond
    · cases call
    · rcases firstIH _ _ hfirst with external | ⟨target, hm, he, ht⟩
      · exact Or.inr ⟨⟨path++[1], .statement second, tail⟩,
          (by simp [ControlContext.statement, statement_root]), (by intro h; cases h), external⟩
      · exact Or.inr ⟨target, (by
          simp only [ControlContext.statement, List.mem_cons, List.mem_append]
          exact Or.inr (Or.inl hm)), he, ht⟩
    · rcases secondIH _ _ hsecond with external | ⟨target, hm, he, ht⟩
      · exact Or.inl external
      · exact Or.inr ⟨target, (by
          simp only [ControlContext.statement, List.mem_cons, List.mem_append]
          exact Or.inr (Or.inr hm)), he, ht⟩
  | ite prep condition yes no prepIH yesIH noIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append,
      List.not_mem_nil, or_false] at member
    rcases member with rfl | ((hprep | rfl) | hyes) | hno
    · cases call
    · rcases prepIH _ _ hprep with external | ⟨target, hm, he, ht⟩
      · exact Or.inr ⟨⟨path++[1], .branch condition yes no, tail⟩,
          (by simp [ControlContext.statement, statement_root]), (by intro h; cases h), external⟩
      · exact Or.inr ⟨target, (by
          simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false]
          exact Or.inr (Or.inl (Or.inl (Or.inl hm)))), he, ht⟩
    · cases call
    · rcases yesIH _ _ hyes with external | ⟨target, hm, he, ht⟩
      · exact Or.inl external
      · exact Or.inr ⟨target, (by
          simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false]
          exact Or.inr (Or.inl (Or.inr hm))), he, ht⟩
    · rcases noIH _ _ hno with external | ⟨target, hm, he, ht⟩
      · exact Or.inl external
      · exact Or.inr ⟨target, (by
          simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false]
          exact Or.inr (Or.inr hm)), he, ht⟩
  | «while» prep condition annotation body prepIH bodyIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append,
      List.not_mem_nil, or_false] at member
    rcases member with rfl | (((rfl | hprep) | rfl) | hbody) | (rfl | rfl)
    · cases call
    · cases call
    · rcases prepIH _ _ hprep with external | ⟨target, hm, he, ht⟩
      · exact Or.inr ⟨⟨path++[2], .loopTest prep condition annotation body, tail⟩,
          (by simp [ControlContext.statement, statement_root]), (by intro h; cases h), external⟩
      · exact Or.inr ⟨target, (by
          simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false]
          exact Or.inr (Or.inl (Or.inl (Or.inl (Or.inr hm))))), he, ht⟩
    · cases call
    · rcases bodyIH _ _ hbody with external | ⟨target, hm, he, ht⟩
      · exact Or.inr ⟨⟨path++[4], .loopNext prep condition annotation body, tail⟩,
          (by simp [ControlContext.statement, statement_root]), (by intro h; cases h), external⟩
      · exact Or.inr ⟨target, (by
          simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false]
          exact Or.inr (Or.inl (Or.inr hm))), he, ht⟩
    · cases call
    · cases call
  | call dst name actuals site =>
    have same : source = ⟨path, .statement (.call dst name actuals site), tail⟩ := by
      simpa only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] using member
    exact Or.inl (congrArg ControlContext.Node.tail same)
  | skip | assign | guard | fact | invariant | checkAccess | loadLane | storeLane |
      load | store | ret | breakLoop | continueLoop =>
    all_goals
      simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at member
      subst source
      cases call

theorem caller_continuation_node (fn : Function) (source : ControlContext.Node)
    (member : source ∈ ControlContext.function fn) (destinations : List Name)
    (callee : Name) (args : List CallArg) (location : Site)
    (call : source.source = .statement (.call destinations callee args location))
    (todo : List Task) (tail : todo.map ControlContext.point = source.tail) :
    ∃ target ∈ ControlContext.function fn, target.matches todo := by
  rcases List.mem_append.mp member with body | finish
  · rcases call_tail fn.body [] [] source body destinations callee args location call with
      empty | ⟨target, hm, he, ht⟩
    · have todoEmpty : todo = [] := List.map_eq_nil_iff.mp (tail.trans empty)
      exact ⟨⟨[], .endFunction, []⟩, by simp [ControlContext.function], todoEmpty⟩
    · refine ⟨target, List.mem_append_left _ hm, ?_⟩
      cases hs : target.source with
      | endFunction => exact False.elim (he hs)
      | _ => simpa only [ControlContext.Node.matches, hs] using tail.trans ht
  · have same : source = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp finish
    rw [same] at call
    cases call

#print axioms caller_continuation_node
end Validator.Lower.FragmentV1.Simulation.Frames
