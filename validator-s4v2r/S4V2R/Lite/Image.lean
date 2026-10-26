import S4Homes.Compiler
import S4Shape.V2.Image
import S4V2R.Lite.Stage.Program

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — the target is the actual recipe compiler output.
namespace S4V2R.Lite
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
open Lower.FragmentV1.S4Homes

@[irreducible] def liteRecipeImage : Image :=
  match (S4Homes.compiler atomicWide).compile_with S4Shape.Callee.Lite.program S4V2R.Lite.Stage.allocation with
  | .ok image => image
  | .error _ => S4Shape.V2.shapeImage

end S4V2R.Lite
