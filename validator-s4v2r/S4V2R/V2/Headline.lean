import S4V2R.V2.Assembly
import S4Shape.V2.Headline

-- @ref LLP 0002.003#118-s4-the-route — compose closed V2 semantic rows with the proved recipe lowering against the unchanged frozen lexer.
namespace S4V2R.V2
open Validator Showcase.FragmentV1

theorem lexer_shape_recipe_refines : Refines lexerS3 shapeRecipeImage.toArtifact :=
  lexer_shape_recipe_refines_of_rows S4Shape.V2.semantic_rows

#print axioms lexer_shape_recipe_refines
end S4V2R.V2
