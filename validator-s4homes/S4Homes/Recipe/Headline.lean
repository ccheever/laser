import S4Homes.Recipe.Assembly
import S4Homes.Recipe.Image
import S4Homes.R1.Actual
import S4Homes.Recipe.R1.Compilation
import S4Homes.Recipe.Unsupported
import S4Homes.Recipe.Rows

/-!
[observed] The exact recipe image refines the frozen lexer. Every semantic row
is closed (`rows_of_compile`); the headline has no hypotheses.
-- @ref LLP 0002.003#115-for-ccheever — the recipe image replaces the incumbent only after its gate.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1 FragmentV1Alloc
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option Elab.async false

theorem lexer_compiles :
    (compiler atomicWide).compile_with lexerS3 lexerAllocation = .ok lexerImage := by
  exact configured_compiles% lexerImage Recipe.R1.candidate_compiles

theorem lexer_encoded_refines_of_rows (rows : Rows atomicWide lexerS3 lexerAllocation lexerImage) :
    Refines lexerS3 lexerImage.toArtifact :=
  lexer_refines_of_rows atomicWide lexerAllocation lexerImage lexer_compiles rows
    (unsupported_steps lexerS3 lexerAllocation lexerImage
      (static_of_compile atomicWide lexerS3 lexerAllocation lexerImage lexer_compiles) home_laws)

theorem lexer_encoded_refines : Refines lexerS3 lexerImage.toArtifact :=
  lexer_encoded_refines_of_rows
    (rows_of_compile lexerS3 lexerAllocation lexerImage lexer_compiles)

#print axioms lexer_compiles
#print axioms lexer_encoded_refines_of_rows
#print axioms lexer_encoded_refines
end Validator.Lower.FragmentV1.S4Homes.Recipe
