import Validator.Lower.FragmentV1.Simulation.Statements.SourceSubtrees

/-!
[inferred] Recover the enclosing while statement from a full source loop-head
node, including its exact path and pending tail.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain the nearest loop and full continuation at header entry.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem statement_head_parent {stmt : Stmt} {path : List Nat} {tail : List ControlPoint}
    {node : ControlContext.Node} {prep body : Stmt} {condition : Expr} {ann : LoopAnn}
    (member : node ∈ ControlContext.statement path tail stmt)
    (point : node.source = .loopHead prep condition ann body) :
    ∃ route, StmtAt route (.while prep condition ann body) stmt ∧ node.path = path++route++[0] := by
  induction stmt generalizing path tail with
  | seq first second ihFirst ihSecond =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append] at member
    rcases member with root | left | right
    · subst node; cases point
    · obtain ⟨route, atPath, he⟩ := ihFirst left
      exact ⟨[0]++route, .seqFirst atPath second, by simpa only [List.append_assoc] using he⟩
    · obtain ⟨route, atPath, he⟩ := ihSecond right
      exact ⟨[1]++route, .seqSecond first atPath, by simpa only [List.append_assoc] using he⟩
  | ite prep' condition' yes no ihPrep ihYes ihNo =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at member
    rcases member with root | prepared | tested | chosenYes | chosenNo
    · subst node; cases point
    · obtain ⟨route, atPath, he⟩ := ihPrep prepared
      exact ⟨[0]++route, .itePrep atPath condition' yes no, by simpa only [List.append_assoc] using he⟩
    · subst node; cases point
    · obtain ⟨route, atPath, he⟩ := ihYes chosenYes
      exact ⟨[2]++route, .iteYes prep' condition' atPath no, by simpa only [List.append_assoc] using he⟩
    · obtain ⟨route, atPath, he⟩ := ihNo chosenNo
      exact ⟨[3]++route, .iteNo prep' condition' yes atPath, by simpa only [List.append_assoc] using he⟩
  | «while» prep' condition' ann' body' ihPrep ihBody =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at member
    rcases member with root | header | prepared | tested | bodyNode | next | broken
    · subst node; cases point
    · subst node
      cases point
      exact ⟨[], .root _, by simp⟩
    · obtain ⟨route, atPath, he⟩ := ihPrep prepared
      exact ⟨[1]++route, .loopPrep atPath condition' ann' body', by simpa only [List.append_assoc] using he⟩
    · subst node; cases point
    · obtain ⟨route, atPath, he⟩ := ihBody bodyNode
      exact ⟨[3]++route, .loopBody prep' condition' ann' atPath, by simpa only [List.append_assoc] using he⟩
    · subst node; cases point
    · subst node; cases point
  | skip | assign destination value | guard condition site code | fact fact
  | invariant clause | checkAccess buffer index fields write check
  | loadLane destination buffer offset check | storeLane buffer offset value check
  | load destination buffer index field check | store buffer index field value check
  | call destinations function args site | ret values | breakLoop | continueLoop =>
    all_goals simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at member
    all_goals subst node; cases point

theorem loop_head_parent (fn : Function) (source : ControlContext.Node) (prep body : Stmt)
    (condition : Expr) (ann : LoopAnn) (member : source ∈ ControlContext.function fn)
    (point : source.source = .loopHead prep condition ann body) :
    ∃ parent ∈ ControlContext.function fn,
      parent.source = .statement (.while prep condition ann body) ∧
      parent.path++[0] = source.path ∧ parent.tail = source.tail := by
  have bodyMember : source ∈ ControlContext.statement [] [] fn.body := by
    rcases List.mem_append.mp member with hb | ending
    · exact hb
    · have he : source = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp ending
      subst source; cases point
  obtain ⟨route, atPath, pathEq⟩ := statement_head_parent bodyMember point
  obtain ⟨innerTail, includes⟩ := atPath.subtree [] []
  have parentMember : (⟨route, .statement (.while prep condition ann body), innerTail⟩ : ControlContext.Node) ∈ ControlContext.function fn := by
    apply List.mem_append_left
    apply includes
    exact source_root_mem _ _ _
  have headerMember : (⟨route++[0], .loopHead prep condition ann body, innerTail⟩ : ControlContext.Node) ∈ ControlContext.function fn := by
    apply List.mem_append_left
    apply includes
    simp [ControlContext.statement]
  have same : (⟨route++[0], .loopHead prep condition ann body, innerTail⟩ : ControlContext.Node) = source := by
    apply source_node_unique fn headerMember member
    simp only [sourceKey, point]
    simp only [List.nil_append] at pathEq
    rw [pathEq]
  have tailEq : innerTail = source.tail := congrArg ControlContext.Node.tail same
  exact ⟨_, parentMember, rfl, by simpa only [List.nil_append] using pathEq.symm, tailEq⟩

theorem loop_head_prep (fn : Function) (parent : ControlContext.Node) (prep body : Stmt)
    (condition : Expr) (ann : LoopAnn) (member : parent ∈ ControlContext.function fn)
    (point : parent.source = .statement (.while prep condition ann body)) :
    (⟨parent.path++[1], .statement prep, .loopTest prep condition ann body::parent.tail⟩ : ControlContext.Node) ∈ ControlContext.function fn := by
  apply source_subtree fn parent (.while prep condition ann body) member point
  have prepared := source_root_mem (parent.path++[1]) (.loopTest prep condition ann body::parent.tail) prep
  simp only [ControlContext.statement, List.mem_cons, List.mem_append, prepared, true_or, or_true]

#print axioms loop_head_parent
end Validator.Lower.FragmentV1.Simulation.Statements
