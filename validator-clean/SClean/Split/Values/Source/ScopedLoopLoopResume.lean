/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedLoopLoopResume.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedLoopLoopPath
import S4Homes.Recipe.QRet.LoopResume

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

theorem break_resume (scopeFrame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : S4Homes.Recipe.QRet.Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (ann : LoopAnn) (rest : List Task)
    (todo : ir.todo = .loopBreak ann::rest) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ S4Homes.StateRel p image a {ir with todo := rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .loopBreak ann := point_eq_head _ _ _ head
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  obtain ⟨stream, symbolic, member, key, destination⟩ := S4Homes.Recipe.QRet.LoopProof.function_breaks h lookup source sourceMember ann point
  obtain ⟨breakNode, breakInImage, breakResolved⟩ := S4Homes.Recipe.QRet.RowSyntax.mapM_source (resolveNode stream.labels) stream.nodes member
  have sameKey : resolvedKey current = resolvedKey breakNode := by
    rw [S4Homes.Recipe.QRet.RowSyntax.resolveNode_key breakResolved, key]
    simp only [resolvedKey, Simulation.Statements.resolvedKey, currentFunction, currentPath, currentSource, (function_lookup lookup).2]
  have sameNode := S4Homes.Recipe.QRet.RowSyntax.node_unique h currentMember breakInImage sameKey
  have start : S4Homes.Recipe.QRet.LoopProof.AtLabel stream a s symbolic.startLabel :=
    ⟨breakNode.code.startByte, S4Homes.Recipe.QRet.RowSyntax.resolveNode_start breakResolved, by simpa only [← sameNode] using pc⟩
  obtain ⟨targetSource, targetSourceMember, targetSymbolic, targetMember, targetKey, targetMatching, flow⟩ := destination
  have data : S4Homes.Recipe.QRet.DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨t, segment, finalData, finishByte, finishLookup, finishPC⟩ := flow_execute scopeFrame codeBase stream flow data start
  obtain ⟨targetNode, targetInImage, targetResolved⟩ := S4Homes.Recipe.QRet.RowSyntax.mapM_source (resolveNode stream.labels) stream.nodes targetMember
  have targetNodeKey := (S4Homes.Recipe.QRet.RowSyntax.resolveNode_key targetResolved).trans targetKey
  have targetFunction : targetNode.function = ir.frame.function :=
    (congrArg Prod.fst targetNodeKey).trans (function_lookup lookup).2
  have targetPath : targetNode.path = targetSource.path := congrArg (fun key : NodeKey => key.2.1) targetNodeKey
  have targetPoint : targetNode.source = targetSource.source := congrArg (fun key : NodeKey => key.2.2) targetNodeKey
  have finishEq : finishByte = targetNode.code.startByte :=
    Option.some.inj (finishLookup.symm.trans (S4Homes.Recipe.QRet.RowSyntax.resolveNode_start targetResolved))
  have target : ControlContext.Current p image a {ir with todo := rest} t := by
    refine ⟨fn, lookup, targetSource, targetSourceMember, targetNode, targetInImage,
      targetFunction, targetPath, targetPoint, ?_, ?_⟩
    · exact S4Homes.Recipe.QRet.LoopProof.pointsMatch_tasks targetSource rest (by simpa only [tail] using targetMatching)
    · simpa only [finishEq] using finishPC
  exact ⟨t, segment, S4Homes.R3.dataRel_relabel finalData rest target⟩


end SClean.Split.Values.Source.ScopedLoop
