import S4Homes.R3.Control.JumpShape
import S4Homes.R3.Control.Extraction
import S4Homes.R3.Control.Unique
import S4Homes.R3.Control.Branch

/-!
[observed] Adapted from S3 Simulation.Statements builder proofs, using the
configured S4 recipes and executable allocator item representation.
-- @ref LLP 0002.003#118-s4-the-route — reuse control structure while changing home recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements
open Simulation.Statements.Jumps
set_option backward.isDefEq.respectTransparency false

theorem jump_entry {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : R3.Static p candidate image)
    {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s)
    (supported : ∀ fn, p.function ir.frame.function = .ok fn →
      Certificate.loopPreparationsSupported fn.body = true) (continue_ : Bool) (rest destination : List Task)
    (todo : ir.todo = .stmt (if continue_ then .continueLoop else .breakLoop)::rest)
    (exited : loopExit continue_ rest = .ok destination) :
    ∃ t, Word.Segment image s t ∧ S4Homes.StateRel p image a {ir with todo := destination} t := by
  let jump : Stmt := if continue_ then .continueLoop else .breakLoop
  have selected : JumpStatement jump := by cases continue_ <;> constructor
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .statement jump := point_eq_head _ _ _ head
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  have fnSupported := supported fn lookup
  obtain ⟨parentSource, parentMember, prep, condition, ann, body, innerRoute, skipped,
    parentPoint, outside, jumpPath, plain, jumpTail⟩ :=
    loop_parent fn source jump selected fnSupported sourceMember point continue_ rest destination tail exited
  obtain ⟨rank, outerRest, outerTail, destinationEq⟩ :=
    loopExit_destination continue_ skipped parentSource.tail plain prep body condition ann rest destination
      (tail.trans jumpTail) exited
  have atPath := function_at_node parentMember parentPoint
  obtain ⟨stream, ctx, exits, continuation, fresh, output, before, after,
    context, run, items, included⟩ := statement_of_occurs h lookup atPath
  obtain ⟨headerMember, breakMember, jumpFresh, isolated, jumpBefore, jumpAfter,
    jumpRun, jumpItems, jumpNodes⟩ := while_jump_shape outside run
  obtain ⟨nodes, shape⟩ := jump_shape selected jumpRun
  have rootMember : rootSymbolic ctx (parentSource.path++[3]++innerRoute)
      {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)} jump jumpFresh ∈ output.nodes := by
    apply jumpNodes
    simp only [nodes, List.mem_singleton]
  obtain ⟨jumpNode, jumpInImage, jumpResolved⟩ :=
    mapM_source (resolveNode stream.labels) stream.nodes (included _ rootMember)
  have sameKey : resolvedKey current = resolvedKey jumpNode := by
    rw [resolveNode_key jumpResolved]
    simp only [resolvedKey, nodeKey, rootSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.2.1, point, jumpPath]
  have sameNode := node_unique h currentMember jumpInImage sameKey
  let targetSymbolic := if continue_ then headSymbolic ctx parentSource.path exits prep condition ann body fresh
    else breakSymbolic ctx parentSource.path exits ann fresh
  have targetMember : targetSymbolic ∈ output.nodes := by cases continue_ <;> assumption
  obtain ⟨targetNode, targetInImage, targetResolved⟩ :=
    mapM_source (resolveNode stream.labels) stream.nodes (included _ targetMember)
  have targetLabel : jumpTarget
      {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)} jump = targetSymbolic.startLabel := by
    cases continue_ <;> rfl
  have gathered : gatherLabels ((before++jumpBefore) ++ .label (labelAt jumpFresh) ::
      .branch false targetSymbolic.startLabel :: .label (labelAt (jumpFresh+1)) :: (jumpAfter++after)) 0 {} =
      .ok (stream.labels, stream.endByte) := by
    simpa only [items, jumpItems, shape, targetLabel, List.cons_append, List.nil_append,
      List.append_assoc] using stream.gathered
  have located : stream.labels.get? (labelAt jumpFresh) = some (itemBytes (before++jumpBefore)) := by
    simpa only [Std.TreeMap.Raw.get?_eq_getElem?, Nat.zero_add] using
      gatherLabels_locates Std.TreeMap.Raw.WF.empty gathered
  have jumpStart : jumpNode.code.startByte = itemBytes (before++jumpBefore) :=
    Option.some.inj ((resolveNode_start jumpResolved).symm.trans located)
  have pcAt : s.machine.pc = a.imageBase + BitVec.ofNat 64 (itemBytes (before++jumpBefore)) := by
    rwa [sameNode, jumpStart] at pc
  have branchItems : stream.symbolic.items = ((before++jumpBefore)++[.label (labelAt jumpFresh)]) ++
      .branch false targetSymbolic.startLabel :: (.label (labelAt (jumpFresh+1)) :: (jumpAfter++after)) := by
    simp only [items, jumpItems, shape, targetLabel, List.cons_append, List.nil_append, List.append_assoc]
  obtain ⟨index, byteIndex, instruction⟩ := branch_at stream
    ((before++jumpBefore)++[.label (labelAt jumpFresh)])
    (.label (labelAt (jumpFresh+1)) :: (jumpAfter++after))
    targetSymbolic.startLabel targetNode.code.startByte branchItems (resolveNode_start targetResolved)
  have branchBytes : itemBytes ((before++jumpBefore)++[.label (labelAt jumpFresh)]) = itemBytes (before++jumpBefore) := by
    rw [itemBytes_append]
    simp only [itemBytes, Nat.add_zero]
  rw [branchBytes] at byteIndex instruction
  have data : R3.DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨segment, nextData⟩ := R3.control_instruction data
    (.branch (BitVec.ofInt 64 ((targetNode.code.startByte : Int) - itemBytes (before++jumpBefore)))) index instruction
    (by simpa only [byteIndex] using pcAt)
  let t := Word.exec (.branch false (BitVec.ofInt 64
    ((targetNode.code.startByte : Int) - itemBytes (before++jumpBefore)))) s
  have targetPC : t.machine.pc = a.imageBase + BitVec.ofNat 64 targetNode.code.startByte := by
    change s.machine.pc + BitVec.ofInt 64 ((targetNode.code.startByte : Int) - itemBytes (before++jumpBefore)) = _
    rw [pcAt]
    exact relative_target a.imageBase _ _
  let targetSource : ControlContext.Node := if continue_ then
    ⟨parentSource.path++[0], .loopHead prep condition ann body, parentSource.tail⟩ else
    ⟨parentSource.path++[5], .loopBreak ann, parentSource.tail⟩
  have targetSourceMember : targetSource ∈ ControlContext.function fn := by
    apply source_subtree fn parentSource (.while prep condition ann body) parentMember parentPoint
    cases continue_ <;> simp [targetSource, ControlContext.statement]
  have targetKey : resolvedKey targetNode = (ctx.fn.name, targetSource.path, targetSource.source) := by
    have key := resolveNode_key targetResolved
    cases continue_ <;> exact key
  have targetFunction : targetNode.function = ir.frame.function :=
    (congrArg Prod.fst targetKey).trans context.2.2.2.2.1
  have targetPath : targetNode.path = targetSource.path := congrArg (fun key : NodeKey => key.2.1) targetKey
  have targetPoint : targetNode.source = targetSource.source := congrArg (fun key : NodeKey => key.2.2) targetKey
  have targetMatches : targetSource.matches destination := by
    cases continue_ <;> simp only [targetSource, destinationEq, Bool.false_eq_true, ite_false,
      ite_true, ControlContext.Node.matches, List.map_cons, ControlContext.point, outerTail]
  have target : ControlContext.Current p image a {ir with todo := destination} t :=
    ⟨fn, lookup, targetSource, targetSourceMember, targetNode, targetInImage,
      targetFunction, targetPath, targetPoint, targetMatches, targetPC⟩
  exact ⟨t, segment, R3.dataRel_relabel nextData _ target⟩

#print axioms jump_entry
end Validator.Lower.FragmentV1.S4Homes.R3.Control
