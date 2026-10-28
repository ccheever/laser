import SClean.PromotionScopeChunk
import SPromote.Step
import SPromote.ChunkLocated
import SPromote.ChunkSafe
import SPromote.SourceRuntime

/-!
[observed] This additive strengthening follows SPromote.Trace.simulate,
unchanged in validator-promote/SPromote/Trace.lean. [inferred] Preserve the
actual promoted access classification as an additional result; the source
footprint remains explicit and is not inferred from data safety.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain checked scope for later cleanup of the real promoted execution.
-/
namespace SClean.PromotionTrace
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem simulate (frame code host : Addr) (instructions : List Arm64.Instr)
    (source target : FragmentV1Machine.State) (context index : Nat)
    (bounds : SPromote.SuccessorBounds.Valid context index)
    (related : SPromote.Boundary.Related frame code host context index source target)
    (sourceRuntime : SPromote.SourceRuntime.Valid code host source) (targetRuntime : SPromote.FrameRuntime.Valid frame target)
    (regions : SPromote.SafetyTransfer.Regions source target) (entryCode : target.entry.input.imageBase = code)
    (decoded : Word.Decodes instructions source) (safe : Word.Safe instructions source)
    (inCode : Word.InCode SInline.inlineRecipeImage.toArtifact instructions source)
    (scope : SPromote.AccessClass.Path frame code SPromote.Context.proposal.taken instructions source)
    (returned : (Word.execute instructions source).machine.pc = host) :
    ∃ promoted, Word.Located SPromote.promotedImage promoted target ∧ Word.Safe promoted target ∧
      SPromote.AccessClass.Path frame code SPromote.Context.proposal.taken promoted target ∧
      SPromote.Boundary.Returned frame code host (Word.execute instructions source) (Word.execute promoted target) := by
  induction instructions generalizing source target context index with
  | nil =>
    have contradiction := sourceRuntime.hostNotCode index (SPromote.SuccessorBounds.source context index bounds)
      (returned.symm.trans related.sourcePC)
    exact False.elim contradiction
  | cons instruction tail ih =>
    have current := SPromote.SourceExecution.current source code index instruction (SPromote.SuccessorBounds.source context index bounds)
      sourceRuntime.entryCode related.sourcePC sourceRuntime.placed decoded.1
    have primitive : SPromote.AccessClass.Primitive frame code SPromote.Context.proposal.taken (SPromote.Context.sourceInstruction index) source := by
      rw [current]
      exact scope.1
    have sourceSafe : ∀ event ∈ Lower.accesses (SPromote.Context.sourceInstruction index) source.machine, FragmentV1Machine.AccessAllowed source event := by
      rw [current]
      exact safe.1
    have nowrap : frame.toNat+25904 ≤ 2^64 := by
      have bound := targetRuntime.nowrap
      rw [targetRuntime.inputFrames,SPromote.FrameRuntime.extent] at bound
      exact bound
    obtain ⟨promoted,chunk,result⟩ := SPromote.Step.execute frame code host context index source target bounds nowrap related primitive
    have located := SPromote.ChunkLocated.chunk frame code host context index source target bounds entryCode related promoted chunk
    have targetSafe := SPromote.ChunkSafe.chunk frame code host context index source target bounds related targetRuntime regions sourceSafe primitive promoted chunk
    have targetScope := PromotionScopeChunk.chunk frame code host context index source target bounds related primitive promoted chunk
    rw [current] at result
    rcases result with ⟨nextContext,nextIndex,nextBounds,nextRelated⟩ | endpoint
    · have nextSource := SPromote.SourceRuntime.after code host source instruction sourceRuntime safe.1
      have nextTarget := SPromote.FrameRuntime.after frame target promoted targetRuntime
      have nextRegions : SPromote.SafetyTransfer.Regions (Word.exec instruction source) (Word.execute promoted target) := by
        simpa only [SPromote.SafetyTransfer.Regions,Word.exec_entry,Word.execute_entry] using regions
      have nextCode : (Word.execute promoted target).entry.input.imageBase = code := by rw [Word.execute_entry]; exact entryCode
      obtain ⟨suffix,suffixLocated,suffixSafe,suffixScope,final⟩ := ih (Word.exec instruction source) (Word.execute promoted target) nextContext nextIndex
        nextBounds nextRelated nextSource nextTarget nextRegions nextCode decoded.2 safe.2 inCode.2 scope.2 returned
      refine ⟨promoted++suffix,(Word.located_append SPromote.promotedImage promoted suffix target).mpr ⟨located,suffixLocated⟩,
        (Word.safe_append promoted suffix target).mpr ⟨targetSafe,suffixSafe⟩,
        (SPromote.AccessClass.append frame code SPromote.Context.proposal.taken promoted suffix target).mpr ⟨targetScope,suffixScope⟩,?_⟩
      rw [Word.execute_append]
      exact final
    · cases tail with
      | nil => exact ⟨promoted,located,targetSafe,targetScope,endpoint⟩
      | cons next rest =>
        have inside := inCode.2.1.2.1
        rw [endpoint.sourcePC] at inside
        have entryBase : (Word.exec instruction source).entry.input.imageBase = code+72 := sourceRuntime.entryCode
        rw [entryBase] at inside
        exact False.elim (sourceRuntime.hostOutside inside)

#print axioms simulate
end SClean.PromotionTrace
