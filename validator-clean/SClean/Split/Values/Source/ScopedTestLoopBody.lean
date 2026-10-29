/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedTestLoopBody.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExpressions
import SClean.Split.Values.Source.ScopedControl
import S4Homes.R3.TestSupport.BranchResolution
import S4Homes.Recipe.TestSupport.NodeUniqueness
import S4Homes.Recipe.TestSupport.StatementExtraction
import S4Homes.Recipe.TestSupport.ExpressionTrace
import S4Homes.Recipe.TestSupport.LoopBodyShape
import Validator.Lower.FragmentV1.Simulation.Statements.LoopBody
import S4Homes.R3.TestSupport.LoopBody
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[inferred] Strengthen the existing test transition using the complete scoped
expression row and scoped control primitive. Syntax evidence is reused unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace SClean.Split.Values.Source.ScopedTests
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes
open Showcase.FragmentV1 FragmentV1Alloc
open Validator.Lower.FragmentV1.Encode (Item Label)
open R3
open R3.TestSupport
open Simulation.Statements (bind_ok point_eq_head branch_parent loop_test_parent function_at_node evalBool_eval relative_target branch_arm source_subtree source_root_mem NodeKey resolvedKey)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
open Simulation.Statements (bind_ok point_eq_head branch_parent loop_test_parent function_at_node evalBool_eval relative_target branch_arm source_subtree source_root_mem NodeKey resolvedKey)

theorem loop_body_entry (scopeFrame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : S4Homes.Recipe.Static S4Homes.atomicWide p candidate image) (expressions : ScopedExpressions.Correct scopeFrame codeBase p image)
    {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (prep body : Stmt) (condition : Expr) (ann : LoopAnn)
    (previous : Option (List Nat)) (rank : List Nat) (rest : List Task)
    (todo : ir.todo = .loopTest prep condition ann body previous::rest)
    (evaluated : evalBool ir.frame ir.state condition = .ok true) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ S4Homes.StateRel p image a {ir with todo := .stmt body::.loopNext prep condition ann body rank::rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .loopTest prep condition ann body := point_eq_head _ _ _ head
  obtain ⟨parentSource, parentSourceMember, parentPoint, parentPath, parentTail⟩ :=
    loop_test_parent fn source prep body condition ann sourceMember point
  have atPath := function_at_node parentSourceMember parentPoint
  obtain ⟨stream, ctx, exits, continuation, fresh, output, before, after,
    context, run, items, included⟩ := S4Homes.Recipe.TestSupport.statement_of_occurs h lookup atPath
  obtain ⟨exprFresh, isolated, prior, bodyFresh, bodyRest,
    exprRun, testMember, breakMember, bodyMember, bodyItems⟩ := S4Homes.Recipe.TestSupport.while_body_shape run
  obtain ⟨branchNode, branchInImage, branchResolved⟩ := R3.TestSupport.mapM_source (resolveNode stream.labels) stream.nodes (included _ testMember)
  obtain ⟨yesNode, yesInImage, yesResolved⟩ := R3.TestSupport.mapM_source (resolveNode stream.labels) stream.nodes (included _ bodyMember)
  obtain ⟨noNode, noInImage, noResolved⟩ := R3.TestSupport.mapM_source (resolveNode stream.labels) stream.nodes (included _ breakMember)
  have sameKey : resolvedKey current = resolvedKey branchNode := by
    rw [R3.TestSupport.resolveNode_key branchResolved]
    simp only [resolvedKey, R3.TestSupport.nodeKey, S4Homes.Recipe.TestSupport.testSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.2.1, point, parentPath]
  have branchEq := S4Homes.Recipe.TestSupport.node_unique h currentMember branchInImage sameKey
  let exprBefore := (before++prior)++[.label (S4Homes.Recipe.TestSupport.labelAt (fresh+3))]
  let controlBefore := exprBefore++isolated.items.reverse
  let endByte := itemBytes controlBefore
  have fullItems : stream.symbolic.items = controlBefore ++
      .compareBranch .x64 false 0 (S4Homes.Recipe.TestSupport.labelAt (fresh+5)) :: .label (S4Homes.Recipe.TestSupport.labelAt (fresh+6)) :: .label (S4Homes.Recipe.TestSupport.labelAt bodyFresh) :: (bodyRest++after) := by
    simp only [items, bodyItems, controlBefore, exprBefore, List.append_assoc, List.cons_append, List.nil_append]
  have gatherBranch : gatherLabels ((before++prior) ++ .label (S4Homes.Recipe.TestSupport.labelAt (fresh+3)) ::
      (isolated.items.reverse ++ .compareBranch .x64 false 0 (S4Homes.Recipe.TestSupport.labelAt (fresh+5)) :: .label (S4Homes.Recipe.TestSupport.labelAt (fresh+6)) :: .label (S4Homes.Recipe.TestSupport.labelAt bodyFresh) :: (bodyRest++after))) 0 {} =
      .ok (stream.labels, stream.endByte) := by
    simpa only [items, bodyItems, List.append_assoc, List.cons_append] using stream.gathered
  have branchLocated : stream.labels.get? (S4Homes.Recipe.TestSupport.labelAt (fresh+3)) = some (itemBytes (before++prior)) := by
    simpa only [Std.TreeMap.Raw.get?_eq_getElem?, Nat.zero_add] using R3.TestSupport.gatherLabels_locates Std.TreeMap.Raw.WF.empty gatherBranch
  have branchStart : branchNode.code.startByte = itemBytes (before++prior) :=
    Option.some.inj ((R3.TestSupport.resolveNode_start branchResolved).symm.trans branchLocated)
  have exprBeforeBytes : itemBytes exprBefore = itemBytes (before++prior) := by
    simp only [exprBefore, R3.TestSupport.itemBytes_append, itemBytes, Nat.add_zero]
  have names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name) := by
    rw [context.2.1]
    exact h.placement.1.2.2.2.2.2.1
  have refs := S4Homes.Recipe.TestSupport.expression_references ctx 0 condition image.poolOffsets names exprRun
  have exprItems : stream.symbolic.items = exprBefore ++ isolated.items.reverse ++
      (.compareBranch .x64 false 0 (S4Homes.Recipe.TestSupport.labelAt (fresh+5)) :: .label (S4Homes.Recipe.TestSupport.labelAt (fresh+6)) :: .label (S4Homes.Recipe.TestSupport.labelAt bodyFresh) :: (bodyRest++after)) := by
    exact fullItems
  have slice := S4Homes.Recipe.TestSupport.expressionSlice_of_certificate h stream ctx 0 condition exprFresh isolated exprBefore
    (.compareBranch .x64 false 0 (S4Homes.Recipe.TestSupport.labelAt (fresh+5)) :: .label (S4Homes.Recipe.TestSupport.labelAt (fresh+6)) :: .label (S4Homes.Recipe.TestSupport.labelAt bodyFresh) :: (bodyRest++after)) exprRun exprItems refs.1 refs.2
  have endEq : itemBytes exprBefore + itemBytes isolated.items.reverse = endByte := (R3.TestSupport.itemBytes_append _ _).symm
  rw [endEq] at slice
  have exprPC : s.machine.pc = a.imageBase + BitVec.ofNat 64 (itemBytes exprBefore) := by
    rw [exprBeforeBytes, ← branchStart, ← branchEq]
    exact pc
  have data : DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨u, evaluatedPath, endPC, result, nextData, _, _⟩ :=
    expressions a ir s ctx 0 condition (itemBytes exprBefore) endByte (.bool true)
      context data slice exprPC (evalBool_eval evaluated)
  have noLookup : stream.labels.get? (S4Homes.Recipe.TestSupport.labelAt (fresh+5)) = some noNode.code.startByte := R3.TestSupport.resolveNode_start noResolved
  obtain ⟨index, controlBytes, instruction⟩ := R3.TestSupport.compareBranch_at stream controlBefore
    (.label (S4Homes.Recipe.TestSupport.labelAt (fresh+6)) :: .label (S4Homes.Recipe.TestSupport.labelAt bodyFresh) :: (bodyRest++after)) .x64 false 0 (S4Homes.Recipe.TestSupport.labelAt (fresh+5)) noNode.code.startByte fullItems noLookup
  have gatherYes : gatherLabels ((controlBefore++[.compareBranch .x64 false 0 (S4Homes.Recipe.TestSupport.labelAt (fresh+5)), .label (S4Homes.Recipe.TestSupport.labelAt (fresh+6))]) ++
      .label (S4Homes.Recipe.TestSupport.labelAt bodyFresh) :: (bodyRest++after)) 0 {} = .ok (stream.labels, stream.endByte) := by
    simpa only [fullItems, List.append_assoc, List.cons_append, List.nil_append] using stream.gathered
  have yesLocated : stream.labels.get? (S4Homes.Recipe.TestSupport.labelAt bodyFresh) = some (endByte+4) := by
    simpa only [Std.TreeMap.Raw.get?_eq_getElem?, Nat.zero_add, R3.TestSupport.itemBytes_append, itemBytes, Nat.add_zero, endByte] using
      R3.TestSupport.gatherLabels_locates Std.TreeMap.Raw.WF.empty gatherYes
  have yesStart : yesNode.code.startByte = endByte+4 :=
    Option.some.inj ((R3.TestSupport.resolveNode_start yesResolved).symm.trans yesLocated)
  obtain ⟨controlPath, finalData⟩ := ScopedControl.instruction nextData
    (.compare .x64 false 0 (BitVec.ofInt 64 ((noNode.code.startByte : Int) - endByte))) index instruction
    (by simpa only [← controlBytes] using endPC) scopeFrame codeBase
  let t := Word.exec (.compareBranch .x64 false 0 (BitVec.ofInt 64 ((noNode.code.startByte : Int) - endByte))) u
  have chosenPC : t.machine.pc = a.imageBase + BitVec.ofNat 64 yesNode.code.startByte := by
    have one : u.machine.x 0 = 1 := result
    change (Arm64.exec (.compareBranch .x64 false 0 (BitVec.ofInt 64 ((noNode.code.startByte : Int) - endByte))) u.machine).pc = _
    simp [Arm64.exec, Arm64.State.read, Arm64.State.readX, Arm64.Width.bits, one, endPC, yesStart, BitVec.ofNat_add, BitVec.add_assoc]
  have chosenKey := R3.TestSupport.resolveNode_key yesResolved
  have chosenFunction : yesNode.function = ir.frame.function := (congrArg Prod.fst chosenKey).trans context.2.2.2.2.1
  have chosenPath : yesNode.path = parentSource.path++[3] := congrArg (fun key : NodeKey => key.2.1) chosenKey
  have chosenSource : yesNode.source = .statement body := congrArg (fun key : NodeKey => key.2.2) chosenKey
  have bodySource : (⟨parentSource.path++[3], .statement body, .loopNext prep condition ann body::parentSource.tail⟩ : ControlContext.Node) ∈ ControlContext.function fn := by
    apply source_subtree fn parentSource (.while prep condition ann body) parentSourceMember parentPoint
    have bodyRoot := source_root_mem (parentSource.path++[3]) (.loopNext prep condition ann body::parentSource.tail) body
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, bodyRoot, true_or, or_true]
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  have target : ControlContext.Current p image a {ir with todo := .stmt body::.loopNext prep condition ann body rank::rest} t := by
    refine ⟨fn, lookup, ⟨parentSource.path++[3], .statement body, .loopNext prep condition ann body::parentSource.tail⟩,
      bodySource, yesNode, yesInImage, chosenFunction, chosenPath, chosenSource, ?_, chosenPC⟩
    simp only [ControlContext.Node.matches, List.map_cons, ControlContext.point, tail, parentTail]
  exact ⟨t, PublicSegments.trans evaluatedPath controlPath, S4Homes.R3.dataRel_relabel finalData _ target⟩

#print axioms loop_body_entry
end SClean.Split.Values.Source.ScopedTests
