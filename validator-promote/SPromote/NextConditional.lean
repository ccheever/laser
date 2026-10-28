import SPromote.ScopedIngress
import SPromote.ScopedTerminal

/-!
[inferred] Entry, terminal return, borrowed pointers, execution and canonical
composition are discharged. Ordinary source IR transitions remain explicit.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — expose the remaining premise without presenting a conditional result as the headline.
-/
namespace SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine

def PublicNext : Prop := ∀ (caller : PublicLowering.Caller) ir next source,
  BufferProvenance.ConfigRegions (· ≠ "$image") ir → PublicLowering.Related caller ir source →
  Showcase.FragmentV1.step SInline.inlineProgram ir = .next next →
  SafeTransition SInline.inlineProgram caller.sourceInput ir.state next.state →
  ∃ target, PublicLowering.Segment caller source target ∧ PublicLowering.Related caller next target

theorem lexer_promoted_refines_of_next (next : PublicNext) : Refines lexerS3 promotedImage.toArtifact :=
  PublicLowering.refines_of_rows ⟨ScopedIngress.ingress,next,ScopedTerminal.terminal⟩

#print axioms lexer_promoted_refines_of_next
end SPromote
