import Validator.Lower.FragmentV1.Simulation.Statements.SourceSubtrees
import Validator.Lower.FragmentV1.Simulation.Statements.StatementExtraction
import Validator.Lower.FragmentV1.Simulation.Statements.StatementShape
import Validator.Lower.FragmentV1.Simulation.Statements.ControlOccurrences

/-!
[inferred] Sequence entry is a zero-instruction source transition. The equal
PCs below come from adjacent actual builder labels, their global resolution,
and unique certified node identities, rather than a control-flow premise.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain the complete sequence continuation in the small-step simulation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem seq_entry {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (first second : Stmt) (rest : List Task)
    (todo : ir.todo = .stmt (.seq first second)::rest) :
    ∃ t, Word.Segment image s t ∧
      StateRel p image a {ir with todo := .stmt first :: .stmt second :: rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .statement (.seq first second) :=
    point_eq_head _ _ _ head
  have atPath := function_at_node sourceMember point
  obtain ⟨stream, ctx, exits, continuation, fresh, isolated, before, after,
    context, run, items, included⟩ := statement_of_occurs h lookup atPath
  obtain ⟨parentMember, childMember, trailing, shape⟩ := seq_roots run
  obtain ⟨parent, parentInImage, parentResolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes
    (included _ parentMember)
  obtain ⟨child, childInImage, childResolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes
    (included _ childMember)
  have sameKey : resolvedKey current = resolvedKey parent := by
    rw [resolveNode_key parentResolved]
    simp only [resolvedKey, nodeKey, rootSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.1, point]
  have parentEq := node_unique h currentMember parentInImage sameKey
  have gathered : gatherLabels (before ++ .label (labelAt fresh) ::
      .label (labelAt (fresh+2)) :: (trailing++after)) 0 {} = .ok (stream.labels, stream.endByte) := by
    have sameItems : stream.symbolic.items = before ++ .label (labelAt fresh) ::
        .label (labelAt (fresh+2)) :: (trailing++after) := by
      simp only [items, shape, List.append_assoc, List.cons_append]
    simpa only [sameItems] using stream.gathered
  obtain ⟨prior, start, priorGathered, labelsGathered⟩ := gatherLabels_split (head := before) gathered
  have priorWF := (gatherLabels_properties _ _ _ _ _ Std.TreeMap.Raw.WF.empty priorGathered).1
  have sameLabels := gatherLabels_consecutive priorWF labelsGathered
  have sameStart : parent.code.startByte = child.code.startByte := by
    apply Option.some.inj
    exact (resolveNode_start parentResolved).symm.trans (sameLabels.trans (resolveNode_start childResolved))
  have childKey := resolveNode_key childResolved
  have childFunction : child.function = ir.frame.function := by
    have key := congrArg Prod.fst childKey
    exact key.trans context.2.2.2.1
  have childPath : child.path = source.path++[0] := congrArg (fun key : NodeKey => key.2.1) childKey
  have childSource : child.source = .statement first := congrArg (fun key : NodeKey => key.2.2) childKey
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  have target : ControlContext.Current p image a {ir with todo := .stmt first :: .stmt second :: rest} s := by
    refine ⟨fn, lookup, ⟨source.path++[0], .statement first, .statement second::source.tail⟩,
      seq_source_child fn source first second sourceMember point, child, childInImage,
      childFunction, childPath, childSource, ?_, ?_⟩
    · simp only [ControlContext.Node.matches, List.map_cons, ControlContext.point, tail]
    · rw [parentEq] at pc
      exact pc.trans (congrArg (fun offset => a.imageBase + BitVec.ofNat 64 offset) sameStart)
  exact ⟨s, Word.Segment.refl image s, stateRel_relabel p image a ir s _ related target⟩

#print axioms seq_entry
end Validator.Lower.FragmentV1.Simulation.Statements
