import S4Homes.Recipe.QRet.LoopFunction
import Validator.Lower.FragmentV1.Simulation.Statements.LoopExit.Resume

/-!
[observed] S3 break-resume argument over S4 DataRel and configured join paths.
-- @ref LLP 0002.003#118-s4-the-route — preserve complete source control and suspended spills on loop exit.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.LoopProof
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc RowSyntax
open Encode (Item Label)
open Simulation.Statements (point_eq_head function_lookup)
set_option backward.isDefEq.respectTransparency false

theorem pointsMatch_tasks (source : ControlContext.Node) (tasks : List Task)
    (h : PointsMatch source (tasks.map ControlContext.point)) : source.matches tasks := by
  cases hs : source.source <;> simp only [PointsMatch, ControlContext.Node.matches, hs] at *
  all_goals first | exact h | exact List.map_eq_nil_iff.mp h

/-- This is a control-path lemma, so it needs no invariant check. The source
step's invariant check is consumed separately by loop_break_source. -/
theorem break_resume {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : QRet.Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (ann : LoopAnn) (rest : List Task)
    (todo : ir.todo = .loopBreak ann::rest) :
    ∃ t, Word.Segment image s t ∧ S4Homes.StateRel p image a {ir with todo := rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .loopBreak ann := point_eq_head _ _ _ head
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  obtain ⟨stream, symbolic, member, key, destination⟩ := function_breaks h lookup source sourceMember ann point
  obtain ⟨breakNode, breakInImage, breakResolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes member
  have sameKey : resolvedKey current = resolvedKey breakNode := by
    rw [resolveNode_key breakResolved, key]
    simp only [resolvedKey, Simulation.Statements.resolvedKey, currentFunction, currentPath, currentSource, (function_lookup lookup).2]
  have sameNode := node_unique h currentMember breakInImage sameKey
  have start : AtLabel stream a s symbolic.startLabel :=
    ⟨breakNode.code.startByte, resolveNode_start breakResolved, by simpa only [← sameNode] using pc⟩
  obtain ⟨targetSource, targetSourceMember, targetSymbolic, targetMember, targetKey, targetMatching, flow⟩ := destination
  have data : QRet.DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨t, segment, finalData, finishByte, finishLookup, finishPC⟩ := flow.execute stream data start
  obtain ⟨targetNode, targetInImage, targetResolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes targetMember
  have targetNodeKey := (resolveNode_key targetResolved).trans targetKey
  have targetFunction : targetNode.function = ir.frame.function :=
    (congrArg Prod.fst targetNodeKey).trans (function_lookup lookup).2
  have targetPath : targetNode.path = targetSource.path := congrArg (fun key : NodeKey => key.2.1) targetNodeKey
  have targetPoint : targetNode.source = targetSource.source := congrArg (fun key : NodeKey => key.2.2) targetNodeKey
  have finishEq : finishByte = targetNode.code.startByte :=
    Option.some.inj (finishLookup.symm.trans (resolveNode_start targetResolved))
  have target : ControlContext.Current p image a {ir with todo := rest} t := by
    refine ⟨fn, lookup, targetSource, targetSourceMember, targetNode, targetInImage,
      targetFunction, targetPath, targetPoint, ?_, ?_⟩
    · exact pointsMatch_tasks targetSource rest (by simpa only [tail] using targetMatching)
    · simpa only [finishEq] using finishPC
  exact ⟨t, segment, dataRel_relabel finalData rest target⟩


#print axioms break_resume
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.LoopProof
