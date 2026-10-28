import SPromote.ShiftedCompletion

/-!
[inferred] Exactly one semantic interface remains. The conditional theorem
uses the canonical Refines package, without changing its caller contract.
This is not the unconditional promotion headline.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — expose the remaining source-footprint proof honestly.
-/
namespace SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def SourceScope : Prop := ∀ a memory target,
  InputContract lexerS3 a memory →
  MachineEntry lexerS3 promotedImage.machine.mem promotedImage.machine.initialized promotedImage.machine.reg a memory target →
  ArtifactEntryFor lexerS3 promotedImage.toArtifact a target →
  ∀ fuel final, FragmentV1Machine.run fuel (ShiftedEntry.state a target) = some final →
    ExternalReturnOnlyAtCompletion SInline.inlineRecipeImage.words fuel (ShiftedEntry.state a target) →
    SourceFootprint.Scoped a.frames a.imageBase fuel (ShiftedEntry.state a target)

theorem lexer_promoted_refines_of_source_scope (scope : SourceScope) : Refines lexerS3 promotedImage.toArtifact := by
  refine ⟨lexerS3_programContract,promoted_compatible,promoted_coverage,?_⟩
  intro a memory target contract machine entry
  exact ShiftedCompletion.pointwise a memory target contract machine entry (scope a memory target contract machine entry)

#print axioms lexer_promoted_refines_of_source_scope
end SPromote
