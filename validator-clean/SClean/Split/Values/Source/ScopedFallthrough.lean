/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedFallthrough.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedControl
import S4Homes.Recipe.Control.FunctionTraversal
import Validator.Lower.FragmentV1.Simulation.Statements.ErasedSource
import S4Homes.R3.Fallthrough
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[inferred] Strengthen the existing erased-statement traversal proof with
public scope, using the scoped control-path executor.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace SClean.Split.Values.Source.ScopedFallthrough
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open FragmentV1Alloc
open S4Homes
open Encode (Item Label)
open R3
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 300000
open Showcase.FragmentV1
open Simulation.Statements
open S4Homes.Recipe.Control
open Control
set_option backward.isDefEq.respectTransparency false

theorem fallthrough (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static atomicWide p candidate image) (homes : HomeLaws) :
    ∀ (a : EntryInput) ir next s, S4Homes.StateRel p image a ir s →
      R3.AtStatement R3.AtomicErased ir → step p ir = .next next → ∀ frame codeBase,
      ∃ t, PublicSegments.Segment image frame codeBase s t ∧ S4Homes.StateRel p image a next t := by
  intro a ir next s related selected sourceStep frame codeBase
  clear homes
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
    S4Homes.Recipe.Control.function_traversal h lookup current currentMember ⟨statement, point, erased⟩
  obtain ⟨start, startMember, startFunction, startPath, startSource, startOffset⟩ := startTarget
  have fnName := (function_lookup lookup).2
  have sameKey : resolvedKey boundary = resolvedKey start := by
    simp only [resolvedKey, boundaryFunction, boundaryPath, boundarySource,
      startFunction, startPath, startSource, fnName]
  have boundaryEq := S4Homes.Recipe.Control.node_unique h boundaryMember startMember sameKey
  have pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 offset := by
    simpa only [boundaryEq, startOffset] using boundaryPC
  have data : R3.DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨t, segment, data, targetPC⟩ := ScopedControl.path path data pc frame codeBase
  obtain ⟨finish, finishMember, finishFunction, finishPath, finishSource, finishOffset⟩ := finishTarget
  have complete : ControlContext.Current p image a {ir with todo := rest} t := by
    refine ⟨fn, lookup, destination, destinationMember, finish, finishMember,
      finishFunction.trans fnName, finishPath, finishSource, ?_, ?_⟩
    · exact R3.Control.stack_matches (destinationStack.trans tail.symm)
    · simpa only [finishOffset] using targetPC
  exact ⟨t, segment, R3.dataRel_relabel data rest complete⟩


#print axioms fallthrough
end SClean.Split.Values.Source.ScopedFallthrough
