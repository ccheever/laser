import SClean.Split.Values.Source.Headline
import SClean.Split.Values.Source.ScopedIngress
import SClean.Split.Values.Source.ScopedTerminal
import SClean.SourceScope

/-!
[inferred] The stronger public-read monitor is closed for the frozen source
program. The existing independent source scope supplies protected-memory
classification as well; neither is inferred from the cleanup value checker.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — obtain real reached-source read provenance before cleanup.
-/
namespace SClean.Split.Values.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SPromote
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem rows : PublicLowering.Rows :=
  ⟨ScopedIngress.ingress,
    public_next_of_frames (frame_scope_of_call_resume call_entry_scope return_resume_scope),
    ScopedTerminal.terminal⟩

theorem complete (caller : PublicLowering.Caller) :
    ∃ instructions, Word.Located SInline.inlineRecipeImage instructions caller.source ∧
      Word.Safe instructions caller.source ∧ PublicScope.Path caller.input.frames caller.input.imageBase instructions caller.source ∧
      SPromote.AccessClass.Path caller.input.frames caller.input.imageBase SPromote.Context.proposal.taken instructions caller.source ∧
      (Word.execute instructions caller.source).machine.pc = caller.source.entry.machine.x 30 := by
  obtain ⟨final,segment,returned⟩ := PublicLowering.complete_path rows caller
  obtain ⟨instructions,equal,located,safe,readScope⟩ := segment
  subst final
  have contract := ShiftedContract.input caller.input caller.memory caller.initial caller.contract caller.machine caller.artifact
  have artifact := ShiftedEntry.artifact caller.input caller.initial caller.artifact
  have runtime := SourceRuntime.entry caller.sourceInput caller.source caller.input.imageBase contract artifact rfl
  have fetched := Word.path_fetched lexerS3 SInline.inlineRecipeImage instructions caller.source PublicLowering.frozen_placement
    runtime.placed runtime.compatible runtime.regions artifact.aligned runtime.nowrap runtime.extent located safe
  have external : ExternalReturnOnlyAtCompletion SInline.inlineRecipeImage.words instructions.length caller.source := by
    apply Word.externalReturn SInline.inlineRecipeImage.toArtifact instructions caller.source fetched.1 fetched.2 returned
    · exact artifact.returnAligned
    · exact artifact.returnOutside
  have footprint := SClean.SourceScope.access_scope caller.input caller.memory caller.initial caller.contract caller.machine caller.artifact
    instructions.length (Word.execute instructions caller.source) (Word.run_of_decodes instructions caller.source fetched.1) external
  have path := SPromote.SourceFootprint.path caller.input.frames caller.input.imageBase instructions caller.source fetched.1 footprint
  exact ⟨instructions,located,safe,readScope,path,returned⟩

#print axioms complete
end SClean.Split.Values.Source
