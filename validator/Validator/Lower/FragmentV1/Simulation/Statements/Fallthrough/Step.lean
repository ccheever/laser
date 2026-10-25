import Validator.Lower.FragmentV1.Simulation.Statements.Split
import Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough.Function

/-!
[inferred] Successful atomic erasures retain the complete source continuation.
The certificate traversal resolves its entry and executes every intervening
conditional join branch, including paths to the function-end boundary.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — erase successful annotations while retaining the entire continuation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem fallthrough_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image) :
    FallthroughSteps p image := by
  intro a ir next s related nonFrame selected sourceStep safe
  clear expressions nonFrame safe
  obtain ⟨statement, rest, erased, todo⟩ := selected
  have same : {ir with todo := .stmt statement::rest} = ir := by
    cases ir
    simp_all
  have source : step p {ir with todo := .stmt statement::rest} = .next next := by
    simpa only [same] using sourceStep
  have successor := erased_source p ir next rest statement erased source
  rw [successor]
  obtain ⟨fn, lookup, current, currentMember, boundary, boundaryMember,
    boundaryFunction, boundaryPath, boundarySource, matching, boundaryPC⟩ := related.completeControl
  have head := current.head_matches ir.todo matching
  rw [todo] at head
  have point : current.source = .statement statement := point_eq_head _ _ _ head
  have tail : rest.map ControlContext.point = current.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  obtain ⟨offset, startTarget, destination, destinationMember, target,
    finishTarget, destinationStack, path⟩ :=
    Fallthrough.function_traversal h lookup current currentMember ⟨statement, point, erased⟩
  obtain ⟨start, startMember, startFunction, startPath, startSource, startOffset⟩ := startTarget
  have fnName := (function_lookup lookup).2
  have sameKey : resolvedKey boundary = resolvedKey start := by
    simp only [resolvedKey, boundaryFunction, boundaryPath, boundarySource,
      startFunction, startPath, startSource, fnName]
  have boundaryEq := node_unique h boundaryMember startMember sameKey
  have pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 offset := by
    simpa only [boundaryEq, startOffset] using boundaryPC
  have data : DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨t, segment, data, targetPC⟩ := path.execute data pc
  obtain ⟨finish, finishMember, finishFunction, finishPath, finishSource, finishOffset⟩ := finishTarget
  have complete : ControlContext.Current p image a {ir with todo := rest} t := by
    refine ⟨fn, lookup, destination, destinationMember, finish, finishMember,
      finishFunction.trans fnName, finishPath, finishSource, ?_, ?_⟩
    · exact Fallthrough.stack_matches (destinationStack.trans tail.symm)
    · simpa only [finishOffset] using targetPC
  exact ⟨t, segment, dataRel_relabel data rest complete⟩

#print axioms fallthrough_steps
end Validator.Lower.FragmentV1.Simulation.Statements
