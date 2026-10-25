import Validator.Lower.FragmentV1.Simulation.Statements.InitialExpressionShape
import Validator.Lower.FragmentV1.Simulation.Statements.SourceSubtrees
import Validator.Lower.FragmentV1.Simulation.Statements.StatementExtraction
import Validator.Lower.FragmentV1.Simulation.Statements.ControlOccurrences

/-!
[inferred] Initial expression slices are tied to the actual current PC by
source-key uniqueness and global label resolution. The execution corollary
uses only the shared ExpressionCorrect hypothesis.
-- @ref LLP 0002.003#34-producers — bridge statement entry to the exact expression-correctness boundary.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem itemBytes_append (first second : List Item) : itemBytes (first++second) = itemBytes first + itemBytes second := by
  induction first with
  | nil => simp [itemBytes]
  | cons item rest ih => cases item <;> simp [itemBytes, ih, Nat.add_assoc]

theorem initial_expression_slice {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) {stmt : Stmt} {expr : Expr} (initial : InitialExpr stmt expr)
    (rest : List Task) (todo : ir.todo = .stmt stmt::rest) :
    ∃ ctx startByte endByte, ContextAt p image ir ctx ∧ ExpressionSlice image ctx 0 expr startByte endByte ∧
      s.machine.pc = a.imageBase + BitVec.ofNat 64 startByte := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .statement stmt := point_eq_head _ _ _ head
  have atPath := function_at_node sourceMember point
  obtain ⟨stream, ctx, exits, continuation, fresh, output, before, after,
    context, run, items, included⟩ := statement_of_occurs h lookup atPath
  obtain ⟨parentMember, isolated, trailing, exprRun, shape⟩ := statement_initial_expression initial run
  obtain ⟨parent, parentInImage, parentResolved⟩ :=
    mapM_source (resolveNode stream.labels) stream.nodes (included _ parentMember)
  have sameKey : resolvedKey current = resolvedKey parent := by
    rw [resolveNode_key parentResolved]
    simp only [resolvedKey, nodeKey, rootSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.1, point]
  have parentEq := node_unique h currentMember parentInImage sameKey
  have gathered : gatherLabels (before ++ .label (labelAt fresh) :: (isolated.items.reverse ++ (trailing++after))) 0 {} =
      .ok (stream.labels, stream.endByte) := by
    simpa only [items, shape, List.cons_append, List.append_assoc] using stream.gathered
  have located : stream.labels.get? (labelAt fresh) = some (itemBytes before) := by
    simpa only [Std.TreeMap.Raw.get?_eq_getElem?, Nat.zero_add] using gatherLabels_locates Std.TreeMap.Raw.WF.empty gathered
  have parentStart : parent.code.startByte = itemBytes before :=
    Option.some.inj ((resolveNode_start parentResolved).symm.trans located)
  have names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name) := by
    rw [context.1]
    exact h.placement.1.2.2.2.2.2.1
  have refs := expression_references ctx 0 expr image.poolOffsets names exprRun
  have exprItems : stream.symbolic.items = (before++[.label (labelAt fresh)]) ++ isolated.items.reverse ++ (trailing++after) := by
    simp only [items, shape, List.append_assoc, List.cons_append, List.nil_append]
  have slice := expressionSlice_of_certificate h stream ctx 0 expr (fresh+2) isolated
    (before++[.label (labelAt fresh)]) (trailing++after) exprRun exprItems refs.1 refs.2
  simp only [itemBytes_append, itemBytes, Nat.add_zero] at slice
  refine ⟨ctx, itemBytes before, itemBytes before + itemBytes isolated.items.reverse, context, slice, ?_⟩
  rw [parentEq, parentStart] at pc
  exact pc

theorem initial_expression_correct {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image)
    {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) {stmt : Stmt} {expr : Expr} (initial : InitialExpr stmt expr)
    (rest : List Task) (todo : ir.todo = .stmt stmt::rest) {value : Value}
    (evaluated : Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value) :
    ∃ ctx endByte t, ContextAt p image ir ctx ∧ Word.Segment image s t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 endByte ∧
      t.machine.x 0 = valueBits value ∧ DataRel p image a ir t ∧ EvaluationFrame a ctx 0 s t := by
  obtain ⟨ctx, startByte, endByte, context, slice, pc⟩ := initial_expression_slice h related initial rest todo
  have data : DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨t, segment, endPC, result, data', frame, _⟩ :=
    expressions a ir s ctx 0 expr startByte endByte value context data slice pc evaluated
  exact ⟨ctx, endByte, t, context, segment, endPC, result, data', frame⟩

#print axioms initial_expression_slice
#print axioms initial_expression_correct
end Validator.Lower.FragmentV1.Simulation.Statements
