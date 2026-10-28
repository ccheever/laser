import SPromote.FrameConditional
import SPromote.ScopedExplicitReturn

/-!
[inferred] Explicit and implicit return preparation are closed. Only scoped
call entry and caller resumption remain arguments to canonical composition.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — identify the remaining frame-scope interfaces precisely.
-/
namespace SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def CallEntryScope : Prop := ∀ frame codeBase,
  ScopedFrames.CallEntryCorrect frame codeBase SInline.inlineProgram SInline.inlineRecipeImage

def ReturnResumeScope : Prop := ∀ frame codeBase,
  ScopedFrames.ReturnResumeCorrect frame codeBase SInline.inlineProgram SInline.inlineRecipeImage

theorem frame_scope_of_call_resume (entry : CallEntryScope) (resume : ReturnResumeScope) : FrameScope := by
  intro caller ir next source _regions related transfer stepped safe
  cases Simulation.Frames.sourceTransfer SInline.inlineProgram ir next transfer stepped with
  | call destinations callee args site tail todo prepared =>
    exact entry caller.input.frames caller.input.imageBase caller.sourceInput ir next source
      destinations callee args site tail related todo prepared safe
  | returned expressions values tail todo evaluated returned =>
    obtain ⟨middle,front,ready⟩ := ScopedReturn.explicit_return caller.input.frames caller.input.imageBase
      SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage ScopedStatementRows.source_static
      ScopedStatementRows.small_frame ScopedStatementRows.small_image S4Homes.home_laws
      (ScopedExpressions.inline_correct caller.input.frames caller.input.imageBase)
      caller.sourceInput ir next source expressions values tail related todo evaluated returned safe
    obtain ⟨target,suffix,relatedNext⟩ := resume caller.input.frames caller.input.imageBase caller.sourceInput ir next middle ready safe
    exact ⟨target,PublicSegments.trans front suffix,relatedNext⟩
  | implicit todo void returned =>
    obtain ⟨middle,front,ready⟩ := ScopedReturn.implicit_return caller.input.frames caller.input.imageBase
      SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage ScopedStatementRows.source_static S4Homes.home_laws
      caller.sourceInput ir next source related todo void returned safe
    obtain ⟨target,suffix,relatedNext⟩ := resume caller.input.frames caller.input.imageBase caller.sourceInput ir next middle ready safe
    exact ⟨target,PublicSegments.trans front suffix,relatedNext⟩

theorem lexer_promoted_refines_of_call_resume (entry : CallEntryScope) (resume : ReturnResumeScope) :
    Refines lexerS3 promotedImage.toArtifact :=
  lexer_promoted_refines_of_frames (frame_scope_of_call_resume entry resume)

#print axioms frame_scope_of_call_resume
#print axioms lexer_promoted_refines_of_call_resume
end SPromote
