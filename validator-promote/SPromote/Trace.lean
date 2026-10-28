import SPromote.Step
import SPromote.ChunkLocated
import SPromote.ChunkSafe
import SPromote.SourceRuntime

/-!
[inferred] The complete finite source path simulates to a located, safe target
path with the same returned observation boundary. Source footprint evidence
remains explicit; it is not inferred from the weaker data-safe theorem.
-- @ref LLP 0002.003#118-s4-the-route — compose exhaustive steps through one real promoted execution.
-/
namespace SPromote.Trace
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem simulate (frame code host : Addr) (instructions : List Arm64.Instr)
    (source target : FragmentV1Machine.State) (context index : Nat)
    (bounds : SuccessorBounds.Valid context index)
    (related : Boundary.Related frame code host context index source target)
    (sourceRuntime : SourceRuntime.Valid code host source) (targetRuntime : FrameRuntime.Valid frame target)
    (regions : SafetyTransfer.Regions source target) (entryCode : target.entry.input.imageBase = code)
    (decoded : Word.Decodes instructions source) (safe : Word.Safe instructions source)
    (inCode : Word.InCode SInline.inlineRecipeImage.toArtifact instructions source)
    (scope : AccessClass.Path frame code Context.proposal.taken instructions source)
    (returned : (Word.execute instructions source).machine.pc = host) :
    ∃ promoted, Word.Located promotedImage promoted target ∧ Word.Safe promoted target ∧
      Boundary.Returned frame code host (Word.execute instructions source) (Word.execute promoted target) := by
  induction instructions generalizing source target context index with
  | nil =>
    have contradiction := sourceRuntime.hostNotCode index (SuccessorBounds.source context index bounds)
      (returned.symm.trans related.sourcePC)
    exact False.elim contradiction
  | cons instruction tail ih =>
    have current := SourceExecution.current source code index instruction (SuccessorBounds.source context index bounds)
      sourceRuntime.entryCode related.sourcePC sourceRuntime.placed decoded.1
    have primitive : AccessClass.Primitive frame code Context.proposal.taken (Context.sourceInstruction index) source := by
      rw [current]
      exact scope.1
    have sourceSafe : ∀ event ∈ Lower.accesses (Context.sourceInstruction index) source.machine, FragmentV1Machine.AccessAllowed source event := by
      rw [current]
      exact safe.1
    have nowrap : frame.toNat+25904 ≤ 2^64 := by
      have bound := targetRuntime.nowrap
      rw [targetRuntime.inputFrames,FrameRuntime.extent] at bound
      exact bound
    obtain ⟨promoted,chunk,result⟩ := Step.execute frame code host context index source target bounds nowrap related primitive
    have located := ChunkLocated.chunk frame code host context index source target bounds entryCode related promoted chunk
    have targetSafe := ChunkSafe.chunk frame code host context index source target bounds related targetRuntime regions sourceSafe primitive promoted chunk
    rw [current] at result
    rcases result with ⟨nextContext,nextIndex,nextBounds,nextRelated⟩ | endpoint
    · have nextSource := SourceRuntime.after code host source instruction sourceRuntime safe.1
      have nextTarget := FrameRuntime.after frame target promoted targetRuntime
      have nextRegions : SafetyTransfer.Regions (Word.exec instruction source) (Word.execute promoted target) := by
        simpa only [SafetyTransfer.Regions,Word.exec_entry,Word.execute_entry] using regions
      have nextCode : (Word.execute promoted target).entry.input.imageBase = code := by rw [Word.execute_entry]; exact entryCode
      obtain ⟨suffix,suffixLocated,suffixSafe,final⟩ := ih (Word.exec instruction source) (Word.execute promoted target) nextContext nextIndex
        nextBounds nextRelated nextSource nextTarget nextRegions nextCode decoded.2 safe.2 inCode.2 scope.2 returned
      refine ⟨promoted++suffix,(Word.located_append promotedImage promoted suffix target).mpr ⟨located,suffixLocated⟩,
        (Word.safe_append promoted suffix target).mpr ⟨targetSafe,suffixSafe⟩,?_⟩
      rw [Word.execute_append]
      exact final
    · cases tail with
      | nil => exact ⟨promoted,located,targetSafe,endpoint⟩
      | cons next rest =>
        have inside := inCode.2.1.2.1
        rw [endpoint.sourcePC] at inside
        have entryBase : (Word.exec instruction source).entry.input.imageBase = code+72 := sourceRuntime.entryCode
        rw [entryBase] at inside
        exact False.elim (sourceRuntime.hostOutside inside)

#print axioms simulate
end SPromote.Trace
