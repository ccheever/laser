import S4V2R.V2.Image
import S4V2R.V2.Stage.Compilation
import S4Homes.R1.Actual

-- @ref LLP 0002.003#34-producers — successful compilation excludes the image fallback and pins the checked snapshot.
namespace S4V2R.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
open Lower.FragmentV1.S4Homes
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem candidate_compiles :
    (S4Homes.compiler atomicWide).compile_with S4Shape.V2.shapeProgram S4Shape.V2.shapeAllocation = .ok Stage.lexerImage := by
  rw [S4Shape.V2.compilation_program_eq,S4Shape.V2.compilation_allocation_eq,
    S4Shape.V2.compilation_allocation_plan]
  exact Stage.candidate_compiles

theorem recipe_compiles :
    (S4Homes.compiler atomicWide).compile_with S4Shape.V2.shapeProgram S4Shape.V2.shapeAllocation = .ok shapeRecipeImage := by
  exact configured_compiles% shapeRecipeImage candidate_compiles

theorem shapeRecipeImage_eq : shapeRecipeImage = Stage.lexerImage :=
  Except.ok.inj (recipe_compiles.symm.trans candidate_compiles)

#print axioms recipe_compiles
#print axioms shapeRecipeImage_eq
end S4V2R.V2
