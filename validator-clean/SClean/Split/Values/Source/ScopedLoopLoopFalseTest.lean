/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedLoopLoopFalseTest.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedLoopLoopResume
import SClean.Split.Values.Source.ScopedExpressions
import S4Homes.Recipe.QRet.LoopFalseTest

/-!
[inferred] Strengthen the existing loop-exit proof with public scope, using
scoped expressions and PC-only corridors with unchanged syntax evidence.
-- @ref LLP 0002.003#118-s4-the-route — retain scope through false tests and loop completion.
-/
namespace SClean.Split.Values.Source.ScopedLoop
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.Recipe S4Homes.Recipe.QRet S4Homes.Recipe.QRet.LoopProof
open FragmentV1Alloc S4Homes.Recipe.QRet.RowSyntax
open Validator.Lower.FragmentV1.Encode (Item Label)
open Simulation.Statements (point_eq_head function_lookup loop_test_parent function_at_node source_subtree evalBool_eval relative_target loop_break_source loop_test_source)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem false_test_branch (scopeFrame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : S4Homes.Recipe.QRet.Static p candidate image) (expressions : ScopedExpressions.Correct scopeFrame codeBase p image)
    {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (prep body : Stmt) (condition : Expr) (ann : LoopAnn)
    (previous : Option (List Nat)) (rest : List Task)
    (todo : ir.todo = .loopTest prep condition ann body previous::rest)
    (evaluated : evalBool ir.frame ir.state condition = .ok false) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ S4Homes.StateRel p image a {ir with todo := .loopBreak ann::rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .loopTest prep condition ann body := point_eq_head _ _ _ head
  obtain ⟨parentSource, parentSourceMember, parentPoint, parentPath, parentTail⟩ :=
    loop_test_parent fn source prep body condition ann sourceMember point
  have atPath := function_at_node parentSourceMember parentPoint
  obtain ⟨stream, ctx, exits, continuation, fresh, output, before, after,
    context, run, items, included⟩ := statement_of_occurs h lookup atPath
  obtain ⟨exprFresh, isolated, prior, bodyFresh, bodyRest,
    exprRun, testMember, breakMember, bodyMember, bodyItems⟩ := S4Homes.Recipe.QRet.RowSyntax.while_body_shape run
  obtain ⟨branchNode, branchInImage, branchResolved⟩ := S4Homes.Recipe.QRet.RowSyntax.mapM_source (resolveNode stream.labels) stream.nodes (included _ testMember)
  obtain ⟨noNode, noInImage, noResolved⟩ := S4Homes.Recipe.QRet.RowSyntax.mapM_source (resolveNode stream.labels) stream.nodes (included _ breakMember)
  have sameKey : resolvedKey current = resolvedKey branchNode := by
    rw [S4Homes.Recipe.QRet.RowSyntax.resolveNode_key branchResolved]
    simp only [resolvedKey, Simulation.Statements.resolvedKey, nodeKey, S4Homes.Recipe.QRet.RowSyntax.testSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.2.1, point, parentPath]
  have branchEq := S4Homes.Recipe.QRet.RowSyntax.node_unique h currentMember branchInImage sameKey
  let exprBefore := (before++prior)++[.label (S4Homes.Recipe.QRet.RowSyntax.labelAt (fresh+3))]
  let controlBefore := exprBefore++isolated.items.reverse
  let endByte := itemBytes controlBefore
  have fullItems : stream.symbolic.items = controlBefore ++
      .compareBranch .x64 false 0 (S4Homes.Recipe.QRet.RowSyntax.labelAt (fresh+5)) :: .label (S4Homes.Recipe.QRet.RowSyntax.labelAt (fresh+6)) :: .label (S4Homes.Recipe.QRet.RowSyntax.labelAt bodyFresh) :: (bodyRest++after) := by
    simp only [items, bodyItems, controlBefore, exprBefore, List.append_assoc, List.cons_append, List.nil_append]
  have gatherBranch : gatherLabels ((before++prior) ++ .label (S4Homes.Recipe.QRet.RowSyntax.labelAt (fresh+3)) ::
      (isolated.items.reverse ++ .compareBranch .x64 false 0 (S4Homes.Recipe.QRet.RowSyntax.labelAt (fresh+5)) :: .label (S4Homes.Recipe.QRet.RowSyntax.labelAt (fresh+6)) :: .label (S4Homes.Recipe.QRet.RowSyntax.labelAt bodyFresh) :: (bodyRest++after))) 0 {} =
      .ok (stream.labels, stream.endByte) := by
    simpa only [items, bodyItems, List.append_assoc, List.cons_append] using stream.gathered
  have branchLocated : stream.labels.get? (S4Homes.Recipe.QRet.RowSyntax.labelAt (fresh+3)) = some (itemBytes (before++prior)) := by
    simpa only [Std.TreeMap.Raw.get?_eq_getElem?, Nat.zero_add] using gatherLabels_locates Std.TreeMap.Raw.WF.empty gatherBranch
  have branchStart : branchNode.code.startByte = itemBytes (before++prior) :=
    Option.some.inj ((S4Homes.Recipe.QRet.RowSyntax.resolveNode_start branchResolved).symm.trans branchLocated)
  have exprBeforeBytes : itemBytes exprBefore = itemBytes (before++prior) := by
    simp only [exprBefore, S4Homes.Recipe.QRet.RowSyntax.itemBytes_append, itemBytes, Nat.add_zero]
  have names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name) := by
    rw [context.2.1]
    exact h.placement.1.2.2.2.2.2.1
  have refs := expression_references ctx 0 condition image.poolOffsets names exprRun
  have exprItems : stream.symbolic.items = exprBefore ++ isolated.items.reverse ++
      (.compareBranch .x64 false 0 (S4Homes.Recipe.QRet.RowSyntax.labelAt (fresh+5)) :: .label (S4Homes.Recipe.QRet.RowSyntax.labelAt (fresh+6)) :: .label (S4Homes.Recipe.QRet.RowSyntax.labelAt bodyFresh) :: (bodyRest++after)) := by
    exact fullItems
  have slice := expressionSlice_of_stream image ctx 0 condition exprFresh isolated exprBefore
    (.compareBranch .x64 false 0 (S4Homes.Recipe.QRet.RowSyntax.labelAt (fresh+5)) :: .label (S4Homes.Recipe.QRet.RowSyntax.labelAt (fresh+6)) :: .label (S4Homes.Recipe.QRet.RowSyntax.labelAt bodyFresh) :: (bodyRest++after))
    stream.labels stream.allLabels stream.endByte exprRun
    (by simpa only [← exprItems] using stream.gathered) stream.pools
    (by simpa only [← exprItems] using stream.instructions) refs.1 refs.2 h.placement.2.1
  have endEq : itemBytes exprBefore + itemBytes isolated.items.reverse = endByte := (S4Homes.Recipe.QRet.RowSyntax.itemBytes_append _ _).symm
  rw [endEq] at slice
  have exprPC : s.machine.pc = a.imageBase + BitVec.ofNat 64 (itemBytes exprBefore) := by
    rw [exprBeforeBytes, ← branchStart, ← branchEq]
    exact pc
  have data : S4Homes.Recipe.QRet.DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨u, evaluatedPath, endPC, result, nextData, _, _⟩ :=
    expressions a ir s ctx 0 condition (itemBytes exprBefore) endByte (.bool false)
      context data slice exprPC (evalBool_eval evaluated)
  have noLookup : stream.labels.get? (S4Homes.Recipe.QRet.RowSyntax.labelAt (fresh+5)) = some noNode.code.startByte := S4Homes.Recipe.QRet.RowSyntax.resolveNode_start noResolved
  obtain ⟨index, controlBytes, instruction⟩ := S4Homes.Recipe.QRet.RowSyntax.compareBranch_at stream controlBefore
    (.label (S4Homes.Recipe.QRet.RowSyntax.labelAt (fresh+6)) :: .label (S4Homes.Recipe.QRet.RowSyntax.labelAt bodyFresh) :: (bodyRest++after)) .x64 false 0 (S4Homes.Recipe.QRet.RowSyntax.labelAt (fresh+5)) noNode.code.startByte fullItems noLookup
  obtain ⟨controlPath, finalData⟩ := ScopedControl.instruction nextData
    (.compare .x64 false 0 (BitVec.ofInt 64 ((noNode.code.startByte : Int) - endByte))) index instruction
    (by simpa only [← controlBytes] using endPC) scopeFrame codeBase
  let t := Word.exec (.compareBranch .x64 false 0 (BitVec.ofInt 64 ((noNode.code.startByte : Int) - endByte))) u
  have chosenPC : t.machine.pc = a.imageBase + BitVec.ofNat 64 noNode.code.startByte := by
    have zero : u.machine.x 0 = 0 := result
    change (Arm64.exec (.compareBranch .x64 false 0 (BitVec.ofInt 64 ((noNode.code.startByte : Int) - endByte))) u.machine).pc = _
    simpa [Arm64.exec, Arm64.State.read, Arm64.State.readX, Arm64.Width.bits, zero, endPC] using
      relative_target a.imageBase endByte noNode.code.startByte
  have chosenKey := S4Homes.Recipe.QRet.RowSyntax.resolveNode_key noResolved
  have chosenFunction : noNode.function = ir.frame.function := (congrArg Prod.fst chosenKey).trans context.2.2.2.2.1
  have chosenPath : noNode.path = parentSource.path++[5] := congrArg (fun key : NodeKey => key.2.1) chosenKey
  have chosenSource : noNode.source = .loopBreak ann := congrArg (fun key : NodeKey => key.2.2) chosenKey
  have breakSource : (⟨parentSource.path++[5], .loopBreak ann, parentSource.tail⟩ : ControlContext.Node) ∈ ControlContext.function fn := by
    apply source_subtree fn parentSource (.while prep condition ann body) parentSourceMember parentPoint
    simp [ControlContext.statement]
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  have target : ControlContext.Current p image a {ir with todo := .loopBreak ann::rest} t := by
    refine ⟨fn, lookup, ⟨parentSource.path++[5], .loopBreak ann, parentSource.tail⟩,
      breakSource, noNode, noInImage, chosenFunction, chosenPath, chosenSource, ?_, chosenPC⟩
    simp only [ControlContext.Node.matches, List.map_cons, ControlContext.point, tail, parentTail]
  exact ⟨t, PublicSegments.trans evaluatedPath controlPath, S4Homes.R3.dataRel_relabel finalData _ target⟩


end SClean.Split.Values.Source.ScopedLoop
