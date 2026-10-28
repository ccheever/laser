import SPromote.Conditional
import SPromote.PointerTrace
import SPromote.ScopeTrace

/-!
[inferred] The borrowed-pointer obligation is discharged by checked source
flow. The remaining public-access obligation is stated over actual prefixes.
This is a conditional theorem, not the requested unconditional headline.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — narrow the remaining canonical-refinement interface without strengthening callers.
-/
namespace SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def SourcePublicScope : Prop := ∀ a memory target,
  InputContract lexerS3 a memory →
  MachineEntry lexerS3 promotedImage.machine.mem promotedImage.machine.initialized promotedImage.machine.reg a memory target →
  ArtifactEntryFor lexerS3 promotedImage.toArtifact a target →
  ∀ fuel final, FragmentV1Machine.run fuel (ShiftedEntry.state a target) = some final →
    ExternalReturnOnlyAtCompletion SInline.inlineRecipeImage.words fuel (ShiftedEntry.state a target) →
    PublicScope.Scoped a.frames a.imageBase fuel (ShiftedEntry.state a target)

theorem source_scope_of_public (publicScope : SourcePublicScope) : SourceScope := by
  intro a memory target contract machine entry fuel final executed externalRun
  obtain ⟨ir,irFuel,irResult,observation,_start,_irRun,_irObserved,_irSafe,_irImmutable,completion⟩ :=
    ShiftedCompletion.source a memory target contract machine entry
  obtain ⟨completedFuel,completedFinal,completedRun,_normal,_observed,dataSafe,fetched,externalPath,_sp,_link,_immutable,_abi,_reserved⟩ := completion
  have same := CompletionUnique.equal SInline.inlineRecipeImage.words (ShiftedEntry.state a target) completedFuel fuel
    completedFinal final completedRun executed externalPath externalRun
  have fuelEq := same.1
  subst completedFuel
  change FragmentV1Machine.DataSafe (ShiftedInput.source a) fuel (ShiftedEntry.state a target) at dataSafe
  change FragmentV1Machine.FetchedPCsValid SInline.inlineRecipeImage.words SInline.inlineRecipeImage.codeBitmap fuel (ShiftedEntry.state a target) at fetched
  have sourceContract := ShiftedContract.input a memory target contract machine entry
  have sourceArtifact := ShiftedEntry.artifact a target entry
  have runtime := SourceRuntime.entry (ShiftedInput.source a) (ShiftedEntry.state a target) a.imageBase sourceContract sourceArtifact rfl
  have related := ShiftedBoundary.related a memory target contract machine entry
  have initialPointers := PointerStep.initial a.frames (ShiftedEntry.state a target).machine related.sourceBase
  obtain ⟨instructions,length,decoded,_final⟩ := SourceExecution.path fuel (ShiftedEntry.state a target) final executed
  have safe := SourceExecution.safe (ShiftedInput.source a) instructions (ShiftedEntry.state a target) decoded
    (by simpa only [length] using dataSafe)
  have inCode := SourceExecution.in_code instructions (ShiftedEntry.state a target) decoded
    (by simpa only [length] using fetched)
  have publicPath := PublicScope.path a.frames a.imageBase instructions (ShiftedEntry.state a target) decoded
    (by simpa only [length] using publicScope a memory target contract machine entry fuel final executed externalRun)
  have footprint := PointerTrace.path a.frames a.imageBase (target.machine.x 30) instructions (ShiftedEntry.state a target) target 0 0
    MachineComposition.root_bounds related runtime entry.frameNoWrap initialPointers.1 initialPointers.2 decoded safe inCode publicPath
  have scopedPath := ScopeTrace.of_path a.frames a.imageBase instructions (ShiftedEntry.state a target) decoded footprint
  simpa only [length] using scopedPath

theorem lexer_promoted_refines_of_public_scope (publicScope : SourcePublicScope) : Refines lexerS3 promotedImage.toArtifact :=
  lexer_promoted_refines_of_source_scope (source_scope_of_public publicScope)

#print axioms source_scope_of_public
#print axioms lexer_promoted_refines_of_public_scope
end SPromote
