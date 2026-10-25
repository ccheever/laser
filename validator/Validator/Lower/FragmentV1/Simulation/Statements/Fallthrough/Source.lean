import Validator.Lower.FragmentV1.Simulation.Statements.SourceSubtrees

/-!
[inferred] Popping an atomic task has a destination in the same complete
source-control tree, including preparation tests, loop markers and function
end. This proves source closure only; machine joins still need execution.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — derive whole-tail source destinations without a continuation oracle.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough
open Showcase.FragmentV1

private theorem lift_tail {small whole : List ControlContext.Node}
    {node : ControlContext.Node} {inner outer : List ControlPoint}
    (includes : ∀ next ∈ small, next ∈ whole)
    (closes : inner = outer ∨ ∃ next ∈ whole,
      next.source ≠ .endFunction ∧ next.source :: next.tail = inner)
    (h : node.tail = inner ∨ ∃ next ∈ small,
      next.source ≠ .endFunction ∧ next.source :: next.tail = node.tail) :
    node.tail = outer ∨ ∃ next ∈ whole,
      next.source ≠ .endFunction ∧ next.source :: next.tail = node.tail := by
  rcases h with same | ⟨next, member, nonEnd, tail⟩
  · rcases closes with external | ⟨next, member, nonEnd, tail⟩
    · exact Or.inl (same.trans external)
    · exact Or.inr ⟨next, member, nonEnd, tail.trans same.symm⟩
  · exact Or.inr ⟨next, includes next member, nonEnd, tail⟩

theorem statement_continuation (statement : Stmt) (path : List Nat) (tail : List ControlPoint)
    (node : ControlContext.Node) (member : node ∈ ControlContext.statement path tail statement) :
    node.tail = tail ∨ ∃ next ∈ ControlContext.statement path tail statement,
      next.source ≠ .endFunction ∧ next.source :: next.tail = node.tail := by
  induction statement generalizing path tail with
  | seq first second ihFirst ihSecond =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append] at member
    rcases member with root | left | right
    · subst node; exact Or.inl rfl
    · apply lift_tail (small := ControlContext.statement (path++[0]) (.statement second::tail) first)
      · intro next hm
        simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, true_or, or_true]
      · refine Or.inr ⟨⟨path++[1], .statement second, tail⟩, ?_, by simp, rfl⟩
        have hm := source_root_mem (path++[1]) tail second
        simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, or_true]
      · exact ihFirst _ _ left
    · apply lift_tail (small := ControlContext.statement (path++[1]) tail second)
      · intro next hm
        simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, or_true]
      · exact Or.inl rfl
      · exact ihSecond _ _ right
  | ite prep condition yes no ihPrep ihYes ihNo =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append,
      List.not_mem_nil, or_false, or_assoc] at member
    rcases member with root | prepared | tested | chosenYes | chosenNo
    · subst node; exact Or.inl rfl
    · apply lift_tail (small := ControlContext.statement (path++[0]) (.branch condition yes no::tail) prep)
      · intro next hm
        simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, true_or, or_true]
      · refine Or.inr ⟨⟨path++[1], .branch condition yes no, tail⟩, ?_, by simp, rfl⟩
        simp [ControlContext.statement]
      · exact ihPrep _ _ prepared
    · subst node; exact Or.inl rfl
    · apply lift_tail (small := ControlContext.statement (path++[2]) tail yes)
      · intro next hm
        simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, true_or, or_true]
      · exact Or.inl rfl
      · exact ihYes _ _ chosenYes
    · apply lift_tail (small := ControlContext.statement (path++[3]) tail no)
      · intro next hm
        simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, or_true]
      · exact Or.inl rfl
      · exact ihNo _ _ chosenNo
  | «while» prep condition ann body ihPrep ihBody =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append,
      List.not_mem_nil, or_false, or_assoc] at member
    rcases member with root | header | prepared | tested | bodyNode | next | broken
    · subst node; exact Or.inl rfl
    · subst node; exact Or.inl rfl
    · apply lift_tail (small := ControlContext.statement (path++[1]) (.loopTest prep condition ann body::tail) prep)
      · intro next hm
        simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, true_or, or_true]
      · refine Or.inr ⟨⟨path++[2], .loopTest prep condition ann body, tail⟩, ?_, by simp, rfl⟩
        simp [ControlContext.statement]
      · exact ihPrep _ _ prepared
    · subst node; exact Or.inl rfl
    · apply lift_tail (small := ControlContext.statement (path++[3]) (.loopNext prep condition ann body::tail) body)
      · intro next hm
        simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, true_or, or_true]
      · refine Or.inr ⟨⟨path++[4], .loopNext prep condition ann body, tail⟩, ?_, by simp, rfl⟩
        simp [ControlContext.statement]
      · exact ihBody _ _ bodyNode
    · subst node; exact Or.inl rfl
    · subst node; exact Or.inl rfl
  | skip | assign destination value | guard condition site code | fact fact
  | invariant clause | checkAccess buffer index fields write check
  | loadLane destination buffer offset check | storeLane buffer offset value check
  | load destination buffer index field check | store buffer index field value check
  | call destinations function args site | ret values | breakLoop | continueLoop =>
    all_goals simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at member
    all_goals subst node
    all_goals exact Or.inl rfl

/-- Source closure retains all pending tasks, rather than only their head. -/
theorem function_continuation (fn : Function) (source : ControlContext.Node)
    (member : source ∈ ControlContext.function fn) (rest : List Task)
    (tail : rest.map ControlContext.point = source.tail) :
    ∃ next ∈ ControlContext.function fn, next.matches rest := by
  by_cases empty : source.tail = []
  · have restEmpty : rest = [] := List.map_eq_nil_iff.mp (tail.trans empty)
    refine ⟨⟨[], .endFunction, []⟩, ?_, ?_⟩
    · simp [ControlContext.function]
    · exact restEmpty
  · rcases List.mem_append.mp member with inBody | ending
    · rcases statement_continuation fn.body [] [] source inBody with same | ⟨next, hm, nonEnd, fullTail⟩
      · exact False.elim (empty same)
      · refine ⟨next, List.mem_append_left _ hm, ?_⟩
        unfold ControlContext.Node.matches
        split
        · contradiction
        · exact tail.trans fullTail.symm
    · have same : source = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp ending
      exact False.elim (empty (congrArg ControlContext.Node.tail same))

#print axioms statement_continuation
#print axioms function_continuation
end Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough
