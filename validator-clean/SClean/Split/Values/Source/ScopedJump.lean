/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedJump.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedControl
import S4Homes.Recipe.Control.JumpShape
import S4Homes.Recipe.Control.Extraction
import S4Homes.Recipe.Control.Unique
import S4Homes.R3.Control.Branch
import S4Homes.R3.Control.JumpExecution
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[inferred] Strengthen the proved jump entry with public scope using the
scoped branch primitive and unchanged source/syntax inversion.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace SClean.Split.Values.Source.ScopedJump
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open FragmentV1Alloc
open S4Homes S4Homes.Recipe.Control
open Encode (Item Label)
open R3
open R3.Control
open Simulation.Statements
open S4Homes.Recipe.Control
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 300000
open Simulation.Statements.Jumps

theorem jump_entry {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) (frame codeBase : Addr)
    {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s)
    (supported : ∀ fn, p.function ir.frame.function = .ok fn →
      Certificate.loopPreparationsSupported fn.body = true) (continue_ : Bool) (rest destination : List Task)
    (todo : ir.todo = .stmt (if continue_ then .continueLoop else .breakLoop)::rest)
    (exited : loopExit continue_ rest = .ok destination) :
    ∃ t, PublicSegments.Segment image frame codeBase s t ∧ S4Homes.StateRel p image a {ir with todo := destination} t := by
  let jump : Stmt := if continue_ then .continueLoop else .breakLoop
  have selected : R3.JumpStatement jump := by cases continue_ <;> constructor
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
    context, run, items, included⟩ := S4Homes.Recipe.Control.statement_of_occurs h lookup atPath
  obtain ⟨headerMember, breakMember, jumpFresh, isolated, jumpBefore, jumpAfter,
    jumpRun, jumpItems, jumpNodes⟩ := S4Homes.Recipe.Control.while_jump_shape outside run
  obtain ⟨nodes, shape⟩ := S4Homes.Recipe.Control.jump_shape selected jumpRun
  have rootMember : S4Homes.Recipe.Control.rootSymbolic ctx (parentSource.path++[3]++innerRoute)
      {exits with broken := S4Homes.Recipe.Control.labelAt (fresh+5), continued := S4Homes.Recipe.Control.labelAt (fresh+2)} jump jumpFresh ∈ output.nodes := by
    apply jumpNodes
    simp only [nodes, List.mem_singleton]
  obtain ⟨jumpNode, jumpInImage, jumpResolved⟩ :=
    mapM_source (resolveNode stream.labels) stream.nodes (included _ rootMember)
  have sameKey : resolvedKey current = resolvedKey jumpNode := by
    rw [R3.Control.resolveNode_key jumpResolved]
    simp only [resolvedKey, R3.Control.nodeKey, S4Homes.Recipe.Control.rootSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.2.1, point, jumpPath]
  have sameNode := S4Homes.Recipe.Control.node_unique h currentMember jumpInImage sameKey
  let targetSymbolic := if continue_ then S4Homes.Recipe.Control.headSymbolic ctx parentSource.path exits prep condition ann body fresh
    else S4Homes.Recipe.Control.breakSymbolic ctx parentSource.path exits ann fresh
  have targetMember : targetSymbolic ∈ output.nodes := by cases continue_ <;> assumption
  obtain ⟨targetNode, targetInImage, targetResolved⟩ :=
    mapM_source (resolveNode stream.labels) stream.nodes (included _ targetMember)
  have targetLabel : S4Homes.Recipe.Control.jumpTarget
      {exits with broken := S4Homes.Recipe.Control.labelAt (fresh+5), continued := S4Homes.Recipe.Control.labelAt (fresh+2)} jump = targetSymbolic.startLabel := by
    cases continue_ <;> rfl
  have gathered : gatherLabels ((before++jumpBefore) ++ .label (S4Homes.Recipe.Control.labelAt jumpFresh) ::
      .branch false targetSymbolic.startLabel :: .label (S4Homes.Recipe.Control.labelAt (jumpFresh+1)) :: (jumpAfter++after)) 0 {} =
      .ok (stream.labels, stream.endByte) := by
    simpa only [items, jumpItems, shape, targetLabel, List.cons_append, List.nil_append,
      List.append_assoc] using stream.gathered
  have located : stream.labels.get? (S4Homes.Recipe.Control.labelAt jumpFresh) = some (itemBytes (before++jumpBefore)) := by
    simpa only [Std.TreeMap.Raw.get?_eq_getElem?, Nat.zero_add] using
      R3.Control.gatherLabels_locates Std.TreeMap.Raw.WF.empty gathered
  have jumpStart : jumpNode.code.startByte = itemBytes (before++jumpBefore) :=
    Option.some.inj ((R3.Control.resolveNode_start jumpResolved).symm.trans located)
  have pcAt : s.machine.pc = a.imageBase + BitVec.ofNat 64 (itemBytes (before++jumpBefore)) := by
    rwa [sameNode, jumpStart] at pc
  have branchItems : stream.symbolic.items = ((before++jumpBefore)++[.label (S4Homes.Recipe.Control.labelAt jumpFresh)]) ++
      .branch false targetSymbolic.startLabel :: (.label (S4Homes.Recipe.Control.labelAt (jumpFresh+1)) :: (jumpAfter++after)) := by
    simp only [items, jumpItems, shape, targetLabel, List.cons_append, List.nil_append, List.append_assoc]
  obtain ⟨index, byteIndex, instruction⟩ := R3.Control.branch_at stream
    ((before++jumpBefore)++[.label (S4Homes.Recipe.Control.labelAt jumpFresh)])
    (.label (S4Homes.Recipe.Control.labelAt (jumpFresh+1)) :: (jumpAfter++after))
    targetSymbolic.startLabel targetNode.code.startByte branchItems (R3.Control.resolveNode_start targetResolved)
  have branchBytes : itemBytes ((before++jumpBefore)++[.label (S4Homes.Recipe.Control.labelAt jumpFresh)]) = itemBytes (before++jumpBefore) := by
    rw [R3.Control.itemBytes_append]
    simp only [itemBytes, Nat.add_zero]
  rw [branchBytes] at byteIndex instruction
  have data : R3.DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨segment, nextData⟩ := ScopedControl.instruction data
    (.branch (BitVec.ofInt 64 ((targetNode.code.startByte : Int) - itemBytes (before++jumpBefore)))) index instruction
    (by simpa only [byteIndex] using pcAt) frame codeBase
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
    have key := R3.Control.resolveNode_key targetResolved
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
end SClean.Split.Values.Source.ScopedJump
