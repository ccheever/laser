import SPromote.NextConditional
import SPromote.ScopedFallthrough
import SPromote.ScopedStructural
import SPromote.ScopedJumps

/-!
[inferred] Erased, structural, break and continue rows are closed. The
remaining semantic rows are an explicit argument to canonical composition.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — narrow the remaining scope premise without claiming an unconditional headline.
-/
namespace SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 300000
set_option backward.isDefEq.respectTransparency false

def SemanticNext : Prop := ∀ (caller : PublicLowering.Caller) ir next source,
  BufferProvenance.ConfigRegions (· ≠ "$image") ir → PublicLowering.Related caller ir source →
  ¬ S4Homes.R3.AtStatement S4Homes.R3.AtomicErased ir → ¬ S4Homes.R3.StructuralCase ir →
  ¬ S4Homes.R3.AtStatement S4Homes.R3.JumpStatement ir →
  Showcase.FragmentV1.step SInline.inlineProgram ir = .next next →
  SafeTransition SInline.inlineProgram caller.sourceInput ir.state next.state →
  ∃ target, PublicLowering.Segment caller source target ∧ PublicLowering.Related caller next target

theorem public_next_of_semantic (semantic : SemanticNext) : PublicNext := by
  intro caller ir next source regions related stepped safe
  have static := S4Homes.Recipe.static_of_compile S4Homes.atomicWide SInline.inlineProgram
    SInline.inlineAllocation SInline.inlineRecipeImage SInline.recipe_compiles
  by_cases erased : S4Homes.R3.AtStatement S4Homes.R3.AtomicErased ir
  · exact ScopedFallthrough.fallthrough _ _ _ static S4Homes.home_laws caller.sourceInput ir next source related erased stepped
      caller.input.frames caller.input.imageBase
  by_cases structure_ : S4Homes.R3.StructuralCase ir
  · exact ScopedStructural.structural_steps _ _ _ static S4Homes.home_laws caller.sourceInput ir next source related structure_ stepped
      caller.input.frames caller.input.imageBase
  by_cases jump : S4Homes.R3.AtStatement S4Homes.R3.JumpStatement ir
  · exact ScopedJumps.jumps _ _ _ static caller.sourceInput ir next source related jump stepped
      caller.input.frames caller.input.imageBase
  exact semantic caller ir next source regions related erased structure_ jump stepped safe

theorem lexer_promoted_refines_of_semantic (semantic : SemanticNext) : Refines lexerS3 promotedImage.toArtifact :=
  lexer_promoted_refines_of_next (public_next_of_semantic semantic)

#print axioms public_next_of_semantic
#print axioms lexer_promoted_refines_of_semantic
end SPromote
