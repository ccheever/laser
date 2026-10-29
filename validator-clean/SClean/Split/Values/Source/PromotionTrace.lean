import SClean.Split.Values.Source.PromotionChunk
import SPromote.StepEdges
import SPromote.ChunkLocated
import SPromote.SourceRuntime

/-!
[inferred] The actual promotion simulation retains the stronger public read
origin and the independent checked borrowed-pointer flow. The result names a
real located promoted path, suitable for deterministic-path uniqueness.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close global source-read provenance on the actual promoted image.
-/
namespace SClean.Split.Values.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1
open SPromote
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem promote_reads (frame code host : Addr) (instructions : List Arm64.Instr)
    (source target : FragmentV1Machine.State) (context index : Nat)
    (bounds : SPromote.SuccessorBounds.Valid context index)
    (related : SPromote.Boundary.Related frame code host context index source target)
    (runtime : SPromote.SourceRuntime.Valid code host source) (nowrap : frame.toNat+25904 ≤ 2^64)
    (entryCode : target.entry.input.imageBase = code)
    (pointerReachable : (SPromote.Pointers.atRow context index).reachable = true)
    (pointers : SPromote.Pointers.Holds frame (SPromote.Pointers.atRow context index) source.machine)
    (decoded : Word.Decodes instructions source) (safe : Word.Safe instructions source)
    (inCode : Word.InCode SInline.inlineRecipeImage.toArtifact instructions source)
    (scope : SPromote.AccessClass.Path frame code SPromote.Context.proposal.taken instructions source)
    (publicBytes : PublicScope.Path frame code instructions source)
    (returned : (Word.execute instructions source).machine.pc = host) :
    ∃ promoted, Word.Located SPromote.promotedImage promoted target ∧ ReadPath frame code 19984 promoted target ∧
      SPromote.Boundary.Returned frame code host (Word.execute instructions source) (Word.execute promoted target) := by
  induction instructions generalizing source target context index with
  | nil =>
    exact False.elim (runtime.hostNotCode index (SPromote.SuccessorBounds.source context index bounds) (returned.symm.trans related.sourcePC))
  | cons instruction rest ih =>
    have current := SPromote.SourceExecution.current source code index instruction (SPromote.SuccessorBounds.source context index bounds)
      runtime.entryCode related.sourcePC runtime.placed decoded.1
    have primitive : SPromote.AccessClass.Primitive frame code SPromote.Context.proposal.taken (SPromote.Context.sourceInstruction index) source := by
      rw [current]
      exact scope.1
    have publicHead : PublicScope.Primitive frame code (SPromote.Context.sourceInstruction index) source := by
      rw [current]
      exact publicBytes.1
    obtain ⟨_position,_valid,_rowContext,rowIndex⟩ := SPromote.ContextLookup.at_row context index bounds.contextBound bounds.lower bounds.upper
    have checked := SPromote.PointerRows.at_row context index bounds.contextBound bounds.lower bounds.upper
    obtain ⟨rule,_classified,ruleCheck,edgeCheck,borrowedCheck⟩ := SPromote.PointerStep.selected _ _ _ checked.1 pointerReachable
    have ruleCheck : rule.check (SPromote.Abstract.atIndex index) (SPromote.Context.sourceInstruction index) = true := by
      simpa only [rowIndex] using ruleCheck
    have afterPointers := SPromote.PointerStep.sound frame code _ (SPromote.Abstract.atIndex index) source _ rule ruleCheck related.sourceBase nowrap
      checked.2 pointers related.constants primitive
    obtain ⟨promoted,chunk,result⟩ := SPromote.StepEdges.execute frame code host context index source target bounds nowrap related primitive
    have located := SPromote.ChunkLocated.chunk frame code host context index source target bounds entryCode related promoted chunk
    have reads := promotion_chunk frame code host context index source target bounds related _ pointers borrowedCheck publicHead promoted chunk
    rw [current] at afterPointers result
    rcases result with ⟨nextContext,nextIndex,nextBounds,nextRelated,member⟩ | endpoint
    · have nextPointers := SPromote.PointerStep.edge frame _ _ rule source.machine instruction edgeCheck afterPointers (nextContext,nextIndex) member
      have nextRuntime := SPromote.SourceRuntime.after code host source instruction runtime safe.1
      have nextCode : (Word.execute promoted target).entry.input.imageBase = code := by rw [Word.execute_entry]; exact entryCode
      obtain ⟨suffix,suffixLocated,suffixReads,final⟩ := ih (Word.exec instruction source) (Word.execute promoted target) nextContext nextIndex
        nextBounds nextRelated nextRuntime nextCode nextPointers.1 nextPointers.2 decoded.2 safe.2 inCode.2 scope.2 publicBytes.2 returned
      refine ⟨promoted++suffix,(Word.located_append SPromote.promotedImage promoted suffix target).mpr ⟨located,suffixLocated⟩,
        (read_path_append frame code 19984 promoted suffix target).mpr ⟨reads,suffixReads⟩,?_⟩
      rw [Word.execute_append]
      exact final
    · cases rest with
      | nil => exact ⟨promoted,located,reads,endpoint⟩
      | cons next tail =>
        have inside := inCode.2.1.2.1
        rw [endpoint.sourcePC] at inside
        have entryBase : (Word.exec instruction source).entry.input.imageBase = code+72 := runtime.entryCode
        rw [entryBase] at inside
        exact False.elim (runtime.hostOutside inside)

#print axioms promote_reads
end SClean.Split.Values.Source
