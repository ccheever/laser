import S4Homes.Compiler
import S4Shape.V2.Image

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — the target is the actual recipe compiler output.
namespace S4V2R.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
open Lower.FragmentV1.S4Homes

@[irreducible] def shapeRecipeImage : Image :=
  match (S4Homes.compiler atomicWide).compile_with S4Shape.V2.shapeProgram S4Shape.V2.shapeAllocation with
  | .ok image => image
  | .error _ => S4Shape.V2.shapeImage

end S4V2R.V2
