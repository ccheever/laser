import S4Homes.Compiler
import Validator.Lower.FragmentV1Alloc.Lexer

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — the target is this compiler's actual image.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1 FragmentV1Alloc

/-- R1 proves success and excludes this fallback. No experimental receipt. -/
@[irreducible] def lexerImage : Image :=
  match (compiler atomicWide).compile_with lexerS3 lexerAllocation with
  | .ok image => image
  | .error _ => FragmentV1Alloc.lexerImage

end Validator.Lower.FragmentV1.S4Homes.Recipe
