import Validator.Lower.FragmentV1.Simulation.Statements.LoopNextSource
import Validator.Lower.FragmentV1.Simulation.Statements.LoopNextShape
import Validator.Lower.FragmentV1.Simulation.Statements.BranchResolution

/-!
[inferred] Loop-next consumes its actual encoded backedge and resumes the
same enclosing loop header with the source rank ghost and complete tail.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain normal-loop backedge and previous-rank timing.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem loop_next_entry {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (prep body : Stmt) (condition : Expr) (ann : LoopAnn)
    (rank : List Nat) (rest : List Task)
    (todo : ir.todo = .loopNext prep condition ann body rank::rest) :
    ∃ t, Word.Segment image s t ∧
      StateRel p image a {ir with todo := .loopHead prep condition ann body (some rank) :: rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .loopNext prep condition ann body := point_eq_head _ _ _ head
  obtain ⟨parentSource, parentSourceMember, parentPoint, parentPath, parentTail⟩ :=
    loop_next_parent fn source prep body condition ann sourceMember point
  have atPath := function_at_node parentSourceMember parentPoint
  obtain ⟨stream, ctx, exits, continuation, fresh, output, before, after,
    context, run, items, included⟩ := statement_of_occurs h lookup atPath
  obtain ⟨headerMember, nextMember, prior, shape⟩ := while_next_roots run
  obtain ⟨header, headerInImage, headerResolved⟩ :=
    mapM_source (resolveNode stream.labels) stream.nodes (included _ headerMember)
  obtain ⟨nextNode, nextInImage, nextResolved⟩ :=
    mapM_source (resolveNode stream.labels) stream.nodes (included _ nextMember)
  have sameKey : resolvedKey current = resolvedKey nextNode := by
    rw [resolveNode_key nextResolved]
    simp only [resolvedKey, nodeKey, nextSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.1, point, parentPath]
  have nextEq := node_unique h currentMember nextInImage sameKey
  have gathered : gatherLabels ((before++prior) ++ .label (labelAt (fresh+4)) ::
      (.branch false (labelAt (fresh+2)) :: .label (labelAt (fresh+5)) :: .label (labelAt (fresh+1)) :: after)) 0 {} =
      .ok (stream.labels, stream.endByte) := by
    simpa only [items, shape, List.cons_append, List.nil_append, List.append_assoc] using stream.gathered
  have located : stream.labels.get? (labelAt (fresh+4)) = some (itemBytes (before++prior)) := by
    simpa only [Std.TreeMap.Raw.get?_eq_getElem?, Nat.zero_add] using gatherLabels_locates Std.TreeMap.Raw.WF.empty gathered
  have nextStart : nextNode.code.startByte = itemBytes (before++prior) :=
    Option.some.inj ((resolveNode_start nextResolved).symm.trans located)
  have pcAt : s.machine.pc = a.imageBase + BitVec.ofNat 64 (itemBytes (before++prior)) := by
    rwa [nextEq, nextStart] at pc
  have branchItems : stream.symbolic.items = ((before++prior)++[.label (labelAt (fresh+4))]) ++
      .branch false (labelAt (fresh+2)) :: (.label (labelAt (fresh+5)) :: .label (labelAt (fresh+1)) :: after) := by
    simp only [items, shape, List.append_assoc, List.cons_append, List.nil_append]
  obtain ⟨index, byteIndex, instruction⟩ := branch_at stream
    ((before++prior)++[.label (labelAt (fresh+4))])
    (.label (labelAt (fresh+5)) :: .label (labelAt (fresh+1)) :: after)
    (labelAt (fresh+2)) header.code.startByte branchItems (resolveNode_start headerResolved)
  have branchBytes : itemBytes ((before++prior)++[.label (labelAt (fresh+4))]) = itemBytes (before++prior) := by
    rw [itemBytes_append]
    simp only [itemBytes, Nat.add_zero]
  rw [branchBytes] at byteIndex instruction
  have data : DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨segment, nextData⟩ := control_instruction data
    (.branch (BitVec.ofInt 64 ((header.code.startByte : Int) - itemBytes (before++prior)))) index instruction
    (by simpa only [byteIndex] using pcAt)
  let t := Word.exec (.branch false (BitVec.ofInt 64 ((header.code.startByte : Int) - itemBytes (before++prior)))) s
  have targetPC : t.machine.pc = a.imageBase + BitVec.ofNat 64 header.code.startByte := by
    change s.machine.pc + BitVec.ofInt 64 ((header.code.startByte : Int) - itemBytes (before++prior)) = _
    rw [pcAt]
    exact relative_target a.imageBase _ _
  have headerKey := resolveNode_key headerResolved
  have headerFunction : header.function = ir.frame.function := by
    have key := congrArg Prod.fst headerKey
    exact key.trans context.2.2.2.1
  have headerPath : header.path = parentSource.path++[0] := congrArg (fun key : NodeKey => key.2.1) headerKey
  have headerSource : header.source = .loopHead prep condition ann body := congrArg (fun key : NodeKey => key.2.2) headerKey
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  have target : ControlContext.Current p image a {ir with todo := .loopHead prep condition ann body (some rank)::rest} t := by
    refine ⟨fn, lookup, ⟨parentSource.path++[0], .loopHead prep condition ann body, parentSource.tail⟩,
      while_source_head fn parentSource prep condition ann body parentSourceMember parentPoint,
      header, headerInImage, headerFunction, headerPath, headerSource, ?_, targetPC⟩
    simp only [ControlContext.Node.matches, List.map_cons, ControlContext.point, tail, parentTail]
  exact ⟨t, segment, dataRel_relabel nextData _ target⟩

#print axioms loop_next_entry
end Validator.Lower.FragmentV1.Simulation.Statements
