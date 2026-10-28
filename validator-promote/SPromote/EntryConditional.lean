import SPromote.CallResumeConditional
import SPromote.ScopedResumeComplete

/-!
[inferred] Caller resumption is closed over actual reloads, result copies,
saved-link return and continuation jumps. Call entry is the sole remaining
scope row required for the requested unconditional refinement.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the exact remaining call-entry premise.
-/
namespace SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1

theorem return_resume_scope : ReturnResumeScope := by
  intro frame codeBase
  exact ScopedResume.complete frame codeBase SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage
    ScopedStatementRows.source_static ScopedStatementRows.small_frame ScopedStatementRows.small_image S4Homes.home_laws

theorem lexer_promoted_refines_of_call_entry (entry : CallEntryScope) : Refines lexerS3 promotedImage.toArtifact :=
  lexer_promoted_refines_of_call_resume entry return_resume_scope

#print axioms return_resume_scope
#print axioms lexer_promoted_refines_of_call_entry
end SPromote
