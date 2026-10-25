import Validator.Lower.FragmentV1.Simulation.Statements.InitialExpression
import Validator.Lower.FragmentV1.Simulation.Statements.BranchExpressionShape
import Validator.Lower.FragmentV1.Simulation.Statements.BranchSource

/-!
[inferred] Conditional test slices are tied to the current branch-node PC,
after source preparation. The preparation statement is recovered from the
complete control tree rather than supplied as an execution hypothesis.
-- @ref LLP 0002.003#34-producers — bridge conditional control to exact expression slices.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem branch_expression_slice {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (condition : Expr) (yes no : Stmt)
    (rest : List Task) (todo : ir.todo = .branch condition yes no::rest) :
    ∃ ctx startByte endByte, ContextAt p image ir ctx ∧ ExpressionSlice image ctx 0 condition startByte endByte ∧
      s.machine.pc = a.imageBase + BitVec.ofNat 64 startByte := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .branch condition yes no := point_eq_head _ _ _ head
  obtain ⟨parentSource, parentSourceMember, prep, parentPoint, parentPath, _⟩ :=
    branch_parent fn source condition yes no sourceMember point
  have atPath := function_at_node parentSourceMember parentPoint
  obtain ⟨stream, ctx, exits, continuation, fresh, output, before, after,
    context, run, items, included⟩ := statement_of_occurs h lookup atPath
  obtain ⟨parentMember, exprFresh, isolated, prior, trailing, exprRun, shape⟩ := ite_expression_shape run
  obtain ⟨parent, parentInImage, parentResolved⟩ :=
    mapM_source (resolveNode stream.labels) stream.nodes (included _ parentMember)
  have sameKey : resolvedKey current = resolvedKey parent := by
    rw [resolveNode_key parentResolved]
    simp only [resolvedKey, nodeKey, branchSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.1, point, parentPath]
  have parentEq := node_unique h currentMember parentInImage sameKey
  have gathered : gatherLabels ((before++prior) ++ .label (labelAt (fresh+2)) :: (isolated.items.reverse ++ (trailing++after))) 0 {} =
      .ok (stream.labels, stream.endByte) := by
    simpa only [items, shape, List.cons_append, List.append_assoc] using stream.gathered
  have located : stream.labels.get? (labelAt (fresh+2)) = some (itemBytes (before++prior)) := by
    simpa only [Std.TreeMap.Raw.get?_eq_getElem?, Nat.zero_add] using gatherLabels_locates Std.TreeMap.Raw.WF.empty gathered
  have parentStart : parent.code.startByte = itemBytes (before++prior) :=
    Option.some.inj ((resolveNode_start parentResolved).symm.trans located)
  have names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name) := by
    rw [context.1]
    exact h.placement.1.2.2.2.2.2.1
  have refs := expression_references ctx 0 condition image.poolOffsets names exprRun
  have exprItems : stream.symbolic.items = ((before++prior)++[.label (labelAt (fresh+2))]) ++ isolated.items.reverse ++ (trailing++after) := by
    simp only [items, shape, List.append_assoc, List.cons_append, List.nil_append]
  have slice := expressionSlice_of_certificate h stream ctx 0 condition exprFresh isolated
    ((before++prior)++[.label (labelAt (fresh+2))]) (trailing++after) exprRun exprItems refs.1 refs.2
  have sliceBytes : itemBytes ((before++prior)++[.label (labelAt (fresh+2))]) = itemBytes (before++prior) := by
    rw [itemBytes_append]
    simp only [itemBytes, Nat.add_zero]
  rw [sliceBytes] at slice
  refine ⟨ctx, itemBytes (before++prior), itemBytes (before++prior) + itemBytes isolated.items.reverse, context, slice, ?_⟩
  rw [parentEq, parentStart] at pc
  exact pc

#print axioms branch_expression_slice
end Validator.Lower.FragmentV1.Simulation.Statements
