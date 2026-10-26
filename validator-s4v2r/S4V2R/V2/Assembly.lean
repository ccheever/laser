import S4V2R.V2.Lowering
import S4V2R.V2.DeployedImage
import S4Shape.V2.Attempt

-- @ref LLP 0002.003#118-s4-the-route — V2 source substitution followed by proved recipe lowering.
namespace S4V2R.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
open Lower.FragmentV1.S4Homes S4Shape

/-- The exact same five semantic row families as the base-compiler assembly. -/
theorem lexer_shape_recipe_refines_of_rows (semantic : S4Shape.V2.SemanticRows) :
    Refines lexerS3 shapeRecipeImage.toArtifact := by
  obtain ⟨complete,observations⟩ := S4Shape.V2.substitution_and_composition
    (S4Shape.V2.entry_transport S4Shape.V2.shape_validated)
    (S4Shape.V2.root_refines_of_rows semantic)
  exact lexer_recipe_refines S4Shape.V2.shapeAllocation shapeRecipeImage recipe_compiles complete observations

#print axioms lexer_recipe_refines
#print axioms lexer_shape_recipe_refines_of_rows
end S4V2R.V2
