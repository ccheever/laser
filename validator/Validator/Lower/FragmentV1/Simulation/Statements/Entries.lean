import Validator.Lower.FragmentV1.Simulation.Statements.SourceSubtrees
import Validator.Lower.FragmentV1.Simulation.Statements.StatementExtraction
import Validator.Lower.FragmentV1.Simulation.Statements.EntryShapes
import Validator.Lower.FragmentV1.Simulation.Statements.EntryLabels
import Validator.Lower.FragmentV1.Simulation.Statements.ControlOccurrences

/-!
[inferred] Conditional and while entry preserve StateRel in zero machine
instructions. Adjacent certified labels and complete source tails establish
the actual successor PC and continuation in each case.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain conditional preparation and loop-header timing.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem ite_entry {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (prep yes no : Stmt) (condition : Expr) (rest : List Task)
    (todo : ir.todo = .stmt (.ite prep condition yes no)::rest) :
    ∃ t, Word.Segment image s t ∧
      StateRel p image a {ir with todo := .stmt prep :: .branch condition yes no :: rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .statement (.ite prep condition yes no) :=
    point_eq_head _ _ _ head
  have atPath := function_at_node sourceMember point
  obtain ⟨stream, ctx, exits, continuation, fresh, isolated, before, after,
    context, run, items, included⟩ := statement_of_occurs h lookup atPath
  obtain ⟨parentMember, childMember, trailing, shape⟩ := ite_roots run
  have shapeItems : stream.symbolic.items = before ++
      .label (rootSymbolic ctx source.path exits (.ite prep condition yes no) fresh).startLabel ::
      .label (rootSymbolic ctx (source.path++[0]) exits prep (fresh+5)).startLabel :: (trailing++after) := by
    simp only [rootSymbolic, items, shape, List.append_assoc, List.cons_append]
  obtain ⟨parent, child, parentInImage, childInImage, parentResolved, childResolved, sameStart⟩ :=
    adjacent_nodes stream (rootSymbolic ctx source.path exits (.ite prep condition yes no) fresh) (rootSymbolic ctx (source.path++[0]) exits prep (fresh+5))
      (included _ parentMember) (included _ childMember) before (trailing++after) shapeItems
  have sameKey : resolvedKey current = resolvedKey parent := by
    rw [resolveNode_key parentResolved]
    simp only [resolvedKey, nodeKey, rootSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.1, point]
  have parentEq := node_unique h currentMember parentInImage sameKey
  have childKey := resolveNode_key childResolved
  have childFunction : child.function = ir.frame.function := by
    have key := congrArg Prod.fst childKey
    exact key.trans context.2.2.2.1
  have childPath : child.path = source.path++[0] := congrArg (fun key : NodeKey => key.2.1) childKey
  have childSource : child.source = .statement prep := congrArg (fun key : NodeKey => key.2.2) childKey
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  have target : ControlContext.Current p image a {ir with todo := .stmt prep :: .branch condition yes no :: rest} s := by
    refine ⟨fn, lookup, ⟨source.path++[0], .statement prep, .branch condition yes no::source.tail⟩,
      ite_source_child fn source prep condition yes no sourceMember point, child, childInImage,
      childFunction, childPath, childSource, ?_, ?_⟩
    · simp only [ControlContext.Node.matches, List.map_cons, ControlContext.point, tail]
    · rw [parentEq] at pc
      exact pc.trans (congrArg (fun offset => a.imageBase + BitVec.ofNat 64 offset) sameStart)
  exact ⟨s, Word.Segment.refl image s, stateRel_relabel p image a ir s _ related target⟩


theorem while_entry {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (prep body : Stmt) (condition : Expr) (ann : LoopAnn) (rest : List Task)
    (todo : ir.todo = .stmt (.while prep condition ann body)::rest) :
    ∃ t, Word.Segment image s t ∧
      StateRel p image a {ir with todo := .loopHead prep condition ann body none :: rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .statement (.while prep condition ann body) :=
    point_eq_head _ _ _ head
  have atPath := function_at_node sourceMember point
  obtain ⟨stream, ctx, exits, continuation, fresh, isolated, before, after,
    context, run, items, included⟩ := statement_of_occurs h lookup atPath
  obtain ⟨parentMember, childMember, trailing, shape⟩ := while_roots run
  have shapeItems : stream.symbolic.items = before ++
      .label (rootSymbolic ctx source.path exits (.while prep condition ann body) fresh).startLabel ::
      .label (headSymbolic ctx source.path exits prep condition ann body fresh).startLabel :: (trailing++after) := by
    simp only [rootSymbolic, headSymbolic, items, shape, List.append_assoc, List.cons_append]
  obtain ⟨parent, child, parentInImage, childInImage, parentResolved, childResolved, sameStart⟩ :=
    adjacent_nodes stream (rootSymbolic ctx source.path exits (.while prep condition ann body) fresh) (headSymbolic ctx source.path exits prep condition ann body fresh)
      (included _ parentMember) (included _ childMember) before (trailing++after) shapeItems
  have sameKey : resolvedKey current = resolvedKey parent := by
    rw [resolveNode_key parentResolved]
    simp only [resolvedKey, nodeKey, rootSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.1, point]
  have parentEq := node_unique h currentMember parentInImage sameKey
  have childKey := resolveNode_key childResolved
  have childFunction : child.function = ir.frame.function := by
    have key := congrArg Prod.fst childKey
    exact key.trans context.2.2.2.1
  have childPath : child.path = source.path++[0] := congrArg (fun key : NodeKey => key.2.1) childKey
  have childSource : child.source = .loopHead prep condition ann body := congrArg (fun key : NodeKey => key.2.2) childKey
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  have target : ControlContext.Current p image a {ir with todo := .loopHead prep condition ann body none :: rest} s := by
    refine ⟨fn, lookup, ⟨source.path++[0], .loopHead prep condition ann body, source.tail⟩,
      while_source_head fn source prep condition ann body sourceMember point, child, childInImage,
      childFunction, childPath, childSource, ?_, ?_⟩
    · simp only [ControlContext.Node.matches, List.map_cons, ControlContext.point, tail]
    · rw [parentEq] at pc
      exact pc.trans (congrArg (fun offset => a.imageBase + BitVec.ofNat 64 offset) sameStart)
  exact ⟨s, Word.Segment.refl image s, stateRel_relabel p image a ir s _ related target⟩


#print axioms ite_entry
#print axioms while_entry
end Validator.Lower.FragmentV1.Simulation.Statements
