import Validator.Lower.FragmentV1.Simulation.Statements.LoopHeadSource
import Validator.Lower.FragmentV1.Simulation.Statements.LoopHeadShape
import Validator.Lower.FragmentV1.Simulation.Statements.StatementExtraction
import Validator.Lower.FragmentV1.Simulation.Statements.EntryLabels
import Validator.Lower.FragmentV1.Simulation.Statements.ControlOccurrences

/-!
[inferred] A successful loop-header source step enters preparation without a
machine instruction. Recover the enclosing source loop and the actual compiler
label supply; retain all pending tasks, including the previous rank ghost.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve invariant-before-preparation timing.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem loop_head_entry {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (prep body : Stmt) (condition : Expr) (ann : LoopAnn)
    (previous : Option (List Nat)) (rest : List Task)
    (todo : ir.todo = .loopHead prep condition ann body previous::rest) :
    ∃ t, Word.Segment image s t ∧
      StateRel p image a {ir with todo := .stmt prep :: .loopTest prep condition ann body previous :: rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .loopHead prep condition ann body := point_eq_head _ _ _ head
  obtain ⟨parentSource, parentSourceMember, parentPoint, parentPath, parentTail⟩ :=
    loop_head_parent fn source prep body condition ann sourceMember point
  have atPath := function_at_node parentSourceMember parentPoint
  obtain ⟨stream, ctx, exits, continuation, fresh, isolated, before, after,
    context, run, items, included⟩ := statement_of_occurs h lookup atPath
  obtain ⟨headerMember, childMember, trailing, shape⟩ := while_prep_roots run
  have shapeItems : stream.symbolic.items = (before++[.label (labelAt fresh)]) ++
      .label (headSymbolic ctx parentSource.path exits prep condition ann body fresh).startLabel ::
      .label (prepSymbolic ctx parentSource.path exits prep fresh).startLabel :: (trailing++after) := by
    simp only [headSymbolic, prepSymbolic, rootSymbolic, items, shape, List.append_assoc, List.cons_append, List.nil_append]
  obtain ⟨header, child, headerInImage, childInImage, headerResolved, childResolved, sameStart⟩ :=
    adjacent_nodes stream (headSymbolic ctx parentSource.path exits prep condition ann body fresh)
      (prepSymbolic ctx parentSource.path exits prep fresh) (included _ headerMember) (included _ childMember)
      (before++[.label (labelAt fresh)]) (trailing++after) shapeItems
  have sameKey : resolvedKey current = resolvedKey header := by
    rw [resolveNode_key headerResolved]
    simp only [resolvedKey, nodeKey, headSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.1, point, parentPath]
  have headerEq := node_unique h currentMember headerInImage sameKey
  have childKey := resolveNode_key childResolved
  have childFunction : child.function = ir.frame.function := by
    have key := congrArg Prod.fst childKey
    exact key.trans context.2.2.2.1
  have childPath : child.path = parentSource.path++[1] := congrArg (fun key : NodeKey => key.2.1) childKey
  have childSource : child.source = .statement prep := congrArg (fun key : NodeKey => key.2.2) childKey
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  have target : ControlContext.Current p image a {ir with todo := .stmt prep :: .loopTest prep condition ann body previous :: rest} s := by
    refine ⟨fn, lookup, ⟨parentSource.path++[1], .statement prep, .loopTest prep condition ann body::parentSource.tail⟩,
      loop_head_prep fn parentSource prep body condition ann parentSourceMember parentPoint,
      child, childInImage, childFunction, childPath, childSource, ?_, ?_⟩
    · simp only [ControlContext.Node.matches, List.map_cons, ControlContext.point, tail, parentTail]
    · rw [headerEq] at pc
      exact pc.trans (congrArg (fun offset => a.imageBase + BitVec.ofNat 64 offset) sameStart)
  exact ⟨s, Word.Segment.refl image s, stateRel_relabel p image a ir s _ related target⟩

#print axioms loop_head_entry
end Validator.Lower.FragmentV1.Simulation.Statements
