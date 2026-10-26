import S4Homes.Recipe.Control.FunctionTraversal
import Validator.Lower.FragmentV1.Simulation.Statements.ErasedSource
import S4Homes.R3.Fallthrough
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
open Showcase.FragmentV1
open Simulation.Statements
open Control
set_option backward.isDefEq.respectTransparency false

theorem fallthrough (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static atomicWide p candidate image) (homes : HomeLaws) :
    R3.FallthroughSteps p image := by
  intro a ir next s related nonFrame selected sourceStep safe
  clear homes nonFrame safe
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
    Control.function_traversal h lookup current currentMember ⟨statement, point, erased⟩
  obtain ⟨start, startMember, startFunction, startPath, startSource, startOffset⟩ := startTarget
  have fnName := (function_lookup lookup).2
  have sameKey : resolvedKey boundary = resolvedKey start := by
    simp only [resolvedKey, boundaryFunction, boundaryPath, boundarySource,
      startFunction, startPath, startSource, fnName]
  have boundaryEq := Control.node_unique h boundaryMember startMember sameKey
  have pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 offset := by
    simpa only [boundaryEq, startOffset] using boundaryPC
  have data : R3.DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨t, segment, data, targetPC⟩ := path.execute data pc
  obtain ⟨finish, finishMember, finishFunction, finishPath, finishSource, finishOffset⟩ := finishTarget
  have complete : ControlContext.Current p image a {ir with todo := rest} t := by
    refine ⟨fn, lookup, destination, destinationMember, finish, finishMember,
      finishFunction.trans fnName, finishPath, finishSource, ?_, ?_⟩
    · exact R3.Control.stack_matches (destinationStack.trans tail.symm)
    · simpa only [finishOffset] using targetPC
  exact ⟨t, segment, R3.dataRel_relabel data rest complete⟩


#print axioms fallthrough
end Validator.Lower.FragmentV1.S4Homes.Recipe
