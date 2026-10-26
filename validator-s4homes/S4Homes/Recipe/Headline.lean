import S4Homes.Recipe.Assembly
import S4Homes.Recipe.Image
import S4Homes.R1.Actual
import S4Homes.Recipe.R1.Compilation
import S4Homes.Recipe.Unsupported

/-!
[inferred] The exact new image has a checked assembly, conditional on the
listed semantic rows. This is not an unconditional refinement theorem.
-- @ref LLP 0002.003#115-for-ccheever — keep the proved incumbent until every row closes.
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

#print axioms lexer_compiles
#print axioms lexer_encoded_refines_of_rows
end Validator.Lower.FragmentV1.S4Homes.Recipe
