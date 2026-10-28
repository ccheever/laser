import SClean.Split.Values.Source.Proof
import SClean.Split.Values.Source.PromotionTrace

/-!
[inferred] Every admitted promoted caller has a real returning path with
ordinary/borrowed/pool-site read provenance. This source theorem has no
cleanup-row premise.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the source read monitor for arbitrary admitted callers.
-/
namespace SClean.Split.Values.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SPromote
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem admitted (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 SPromote.promotedImage.machine.mem SPromote.promotedImage.machine.initialized SPromote.promotedImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 SPromote.promotedImage.toArtifact a target) :
    ∃ instructions, Word.Located SPromote.promotedImage instructions target ∧
      ReadPath a.frames a.imageBase 19984 instructions target ∧
      (Word.execute instructions target).machine.pc = target.entry.machine.x 30 := by
  let caller : PublicLowering.Caller := ⟨a,memory,target,contract,machine,entry⟩
  obtain ⟨instructions,located,safe,publicBytes,scope,returned⟩ := complete caller
  have sourceContract := ShiftedContract.input a memory target contract machine entry
  have sourceArtifact := ShiftedEntry.artifact a target entry
  have runtime := SPromote.SourceRuntime.entry caller.sourceInput caller.source a.imageBase sourceContract sourceArtifact rfl
  have fetched := Word.path_fetched lexerS3 SInline.inlineRecipeImage instructions caller.source PublicLowering.frozen_placement
    runtime.placed runtime.compatible runtime.regions sourceArtifact.aligned runtime.nowrap runtime.extent located safe
  have related := SPromote.ShiftedBoundary.related a memory target contract machine entry
  have initialPointers := SPromote.PointerStep.initial a.frames caller.source.machine related.sourceBase
  have nowrap : a.frames.toNat+25904 ≤ 2^64 := by
    simpa only [Region.NoWrap,privateFrameRegion,SPromote.FrameRuntime.extent] using entry.frameNoWrap
  have snapshot := SPromote.PathCompletion.snapshot a target entry
  have entryCode : target.entry.input.imageBase = a.imageBase := congrArg EntryInput.imageBase snapshot.1
  have host : (Word.execute instructions caller.source).machine.pc = target.machine.x 30 := returned
  obtain ⟨promoted,promotedLocated,promotedReads,endpoint⟩ := promote_reads a.frames a.imageBase (target.machine.x 30)
    instructions caller.source target 0 0 SPromote.MachineComposition.root_bounds related runtime nowrap entryCode
    initialPointers.1 initialPointers.2 fetched.1 safe fetched.2 scope publicBytes host
  exact ⟨promoted,promotedLocated,promotedReads,
    endpoint.targetPC.trans (congrArg (fun state : Arm64.State => state.x 30) snapshot.2.2).symm⟩

#print axioms admitted
end SClean.Split.Values.Source
