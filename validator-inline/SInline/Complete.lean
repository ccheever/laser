import SInline.ScanEdges
import SInline.ScanDecimal
import SInline.ScanQuoted

-- @ref LLP 0002.003#118-s4-the-route — close every actual inline scanner row and reuse the checked root, recipe lowering and canonical transport unchanged.
namespace SInline
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

 theorem lexer_inline_recipe_refines : Refines lexerS3 inlineRecipeImage.toArtifact :=
   recipe_refines_of_remaining ⟨ScanEdges.route,ScanDecimal.route,ScanQuoted.route⟩

#print axioms lexer_inline_recipe_refines
end SInline
