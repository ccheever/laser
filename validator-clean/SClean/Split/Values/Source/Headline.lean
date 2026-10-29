/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/Headline.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.EntryConditional
import SClean.Split.Values.Source.ScopedCallComplete
import SClean.Split.Values.Source.ScopedCallSetupComplete

/-!
[inferred] Close the remaining call-entry monitor with scoped spill and
argument preparation, then compose the proved promotion-only artifact.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the exact artifact refinement without hypotheses.
-/
namespace SClean.Split.Values.Source
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1

theorem call_entry_scope : CallEntryScope := by
  intro frame codeBase
  apply ScopedCall.correct frame codeBase SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage
    ScopedStatementRows.source_static ScopedStatementRows.small_frame ScopedStatementRows.small_image
  exact ScopedCall.setup_before_bl frame codeBase SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage
    ScopedStatementRows.source_static ScopedStatementRows.small_frame ScopedStatementRows.small_image
    (ScopedExpressions.inline_correct frame codeBase)

end SClean.Split.Values.Source
