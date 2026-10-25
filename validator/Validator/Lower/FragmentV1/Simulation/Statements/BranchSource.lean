import Validator.Lower.FragmentV1.Simulation.Statements.SourceSubtrees

/-!
[inferred] A branch point identifies its enclosing conditional and exact
continuation even though the preparation statement is absent from the task.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — select conditional arms with the entire pending tail.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem statement_branch_parent {stmt : Stmt} {path : List Nat} {tail : List ControlPoint}
    {node : ControlContext.Node} {condition : Expr} {yes no : Stmt}
    (member : node ∈ ControlContext.statement path tail stmt)
    (point : node.source = .branch condition yes no) :
    ∃ parent ∈ ControlContext.statement path tail stmt, ∃ prep,
      parent.source = .statement (.ite prep condition yes no) ∧ parent.path++[1] = node.path ∧ parent.tail = node.tail := by
  induction stmt generalizing path tail with
  | seq first second ihFirst ihSecond =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append] at member
    rcases member with root | left | right
    · subst node; cases point
    · obtain ⟨parent, hp, prep, hs, hpath, ht⟩ := ihFirst left
      exact ⟨parent, by simp only [ControlContext.statement, List.mem_cons, List.mem_append, hp, true_or, or_true], prep, hs, hpath, ht⟩
    · obtain ⟨parent, hp, prep, hs, hpath, ht⟩ := ihSecond right
      exact ⟨parent, by simp only [ControlContext.statement, List.mem_cons, List.mem_append, hp, or_true], prep, hs, hpath, ht⟩
  | ite prep condition' yes' no' ihPrep ihYes ihNo =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at member
    rcases member with root | prepared | tested | chosenYes | chosenNo
    · subst node; cases point
    · obtain ⟨parent, hp, prep', hs, hpath, ht⟩ := ihPrep prepared
      exact ⟨parent, by simp only [ControlContext.statement, List.mem_cons, List.mem_append, hp, true_or, or_true], prep', hs, hpath, ht⟩
    · subst node
      cases point
      exact ⟨⟨path, .statement (.ite prep condition yes no), tail⟩, List.mem_cons_self, prep, rfl, rfl, rfl⟩
    · obtain ⟨parent, hp, prep', hs, hpath, ht⟩ := ihYes chosenYes
      exact ⟨parent, by simp only [ControlContext.statement, List.mem_cons, List.mem_append, hp, true_or, or_true], prep', hs, hpath, ht⟩
    · obtain ⟨parent, hp, prep', hs, hpath, ht⟩ := ihNo chosenNo
      exact ⟨parent, by simp only [ControlContext.statement, List.mem_cons, List.mem_append, hp, or_true], prep', hs, hpath, ht⟩
  | «while» prep condition' ann body ihPrep ihBody =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at member
    rcases member with root | header | prepared | tested | bodyNode | next | broken
    · subst node; cases point
    · subst node; cases point
    · obtain ⟨parent, hp, prep', hs, hpath, ht⟩ := ihPrep prepared
      exact ⟨parent, by simp only [ControlContext.statement, List.mem_cons, List.mem_append, hp, true_or, or_true], prep', hs, hpath, ht⟩
    · subst node; cases point
    · obtain ⟨parent, hp, prep', hs, hpath, ht⟩ := ihBody bodyNode
      exact ⟨parent, by simp only [ControlContext.statement, List.mem_cons, List.mem_append, hp, true_or, or_true], prep', hs, hpath, ht⟩
    · subst node; cases point
    · subst node; cases point
  | skip | assign destination value | guard condition site code | fact fact
  | invariant clause | checkAccess buffer index fields write check
  | loadLane destination buffer offset check | storeLane buffer offset value check
  | load destination buffer index field check | store buffer index field value check
  | call destinations function args site | ret values | breakLoop | continueLoop =>
    all_goals simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at member
    all_goals subst node; cases point

theorem branch_parent (fn : Function) (source : ControlContext.Node) (condition : Expr) (yes no : Stmt)
    (member : source ∈ ControlContext.function fn) (point : source.source = .branch condition yes no) :
    ∃ parent ∈ ControlContext.function fn, ∃ prep,
      parent.source = .statement (.ite prep condition yes no) ∧ parent.path++[1] = source.path ∧ parent.tail = source.tail := by
  rcases List.mem_append.mp member with body | ending
  · obtain ⟨parent, hp, prep, hs, hpath, ht⟩ := statement_branch_parent body point
    exact ⟨parent, List.mem_append_left _ hp, prep, hs, hpath, ht⟩
  · have he : source = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp ending
    subst source; cases point

theorem branch_arm (fn : Function) (parent : ControlContext.Node) (prep : Stmt) (condition : Expr) (yes no : Stmt)
    (member : parent ∈ ControlContext.function fn) (point : parent.source = .statement (.ite prep condition yes no)) (chosen : Bool) :
    (⟨parent.path++[if chosen then 2 else 3], .statement (if chosen then yes else no), parent.tail⟩ : ControlContext.Node) ∈
      ControlContext.function fn := by
  apply source_subtree fn parent (.ite prep condition yes no) member point
  cases chosen <;> simp [ControlContext.statement, source_root_mem]

#print axioms branch_parent
#print axioms branch_arm
end Validator.Lower.FragmentV1.Simulation.Statements
