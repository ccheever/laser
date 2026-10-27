import Layout.Composition
import S4V2R.V2.Headline

-- @ref LLP 0002.003#118-s4-the-route — [inferred] verify that the conditional layout interface composes with the exact existing V2 headline.
namespace Layout
open Validator Showcase.FragmentV1 Lower.FragmentV1

/-- Conditional wiring only: this does not construct a transfer or prove a
laid-out image. The V2 instance remains blocked on semantic checker soundness. -/
theorem v2_refines_of_transfer (new : FragmentV1Machine.Artifact)
    (transfer : Composition.Transfer lexerS3 S4V2R.V2.shapeRecipeImage.toArtifact new) :
    Refines lexerS3 new :=
  Composition.refines_of_transfer _ _ _ S4V2R.V2.lexer_shape_recipe_refines transfer

end Layout
