import SPromote.EntryConditional
import SPromote.ScopedCallComplete
import SPromote.ScopedCallSetupComplete

/-!
[inferred] Close the remaining call-entry monitor with scoped spill and
argument preparation, then compose the proved promotion-only artifact.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the exact artifact refinement without hypotheses.
-/
namespace SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1

theorem call_entry_scope : CallEntryScope := by
  intro frame codeBase
  apply ScopedCall.correct frame codeBase SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage
    ScopedStatementRows.source_static ScopedStatementRows.small_frame ScopedStatementRows.small_image
  exact ScopedCall.setup_before_bl frame codeBase SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage
    ScopedStatementRows.source_static ScopedStatementRows.small_frame ScopedStatementRows.small_image
    (ScopedExpressions.inline_correct frame codeBase)

theorem lexer_promoted_refines : Refines lexerS3 promotedImage.toArtifact :=
  lexer_promoted_refines_of_call_entry call_entry_scope

#print axioms call_entry_scope
#print axioms lexer_promoted_refines
end SPromote
