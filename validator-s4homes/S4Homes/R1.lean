import S4Homes.R1.Actual
import S4Homes.Attempt

/-!
[observed] R1 identifies the actual irreducible image from the staged compilation.
-- @ref LLP 0002.003#118-s4-the-route — exact configured compilation, without a monolithic reduction.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R1
open Showcase.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000

theorem lexer_compiles :
    (S4Homes.compiler nozeroWide).compile_with lexerS3 lexerAllocation =
      .ok S4Homes.lexerImage := by
  exact configured_compiles% S4Homes.lexerImage

theorem lexerImage_eq : S4Homes.lexerImage = R1.lexerImage :=
  Except.ok.inj (lexer_compiles.symm.trans candidate_compiles)

#print axioms lexerImage_eq
#print axioms lexer_compiles
end Validator.Lower.FragmentV1.S4Homes.R1

namespace Validator.Lower.FragmentV1.S4Homes
open Showcase.FragmentV1 Lower.FragmentV1Alloc

-- Verify the exact replacement in the same namespace as Attempt's row.
example : (compiler nozeroWide).compile_with lexerS3 lexerAllocation = .ok lexerImage := by
  exact configured_compiles% lexerImage
end Validator.Lower.FragmentV1.S4Homes
