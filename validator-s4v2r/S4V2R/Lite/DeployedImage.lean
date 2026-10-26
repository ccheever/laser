import S4V2R.Lite.Image
import S4V2R.Lite.Stage.Compilation
import S4Homes.R1.Actual

-- @ref LLP 0002.003#34-producers — successful compilation excludes the image fallback and pins the checked snapshot.
namespace S4V2R.Lite
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
open Lower.FragmentV1.S4Homes
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem candidate_compiles :
    (S4Homes.compiler atomicWide).compile_with S4Shape.Callee.Lite.program S4V2R.Lite.Stage.allocation = .ok Stage.lexerImage := by
  exact Stage.candidate_compiles

theorem recipe_compiles :
    (S4Homes.compiler atomicWide).compile_with S4Shape.Callee.Lite.program S4V2R.Lite.Stage.allocation = .ok liteRecipeImage := by
  exact configured_compiles% liteRecipeImage candidate_compiles

theorem liteRecipeImage_eq : liteRecipeImage = Stage.lexerImage :=
  Except.ok.inj (recipe_compiles.symm.trans candidate_compiles)

#print axioms recipe_compiles
#print axioms liteRecipeImage_eq
end S4V2R.Lite
