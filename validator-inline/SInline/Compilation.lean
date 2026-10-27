import SInline.Stage.Compilation
import SInline.Image

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


theorem recipe_compiles : (S4Homes.compiler atomicWide).compile_with inlineProgram inlineAllocation = .ok inlineRecipeImage := by
  change (S4Homes.compiler atomicWide).compile_with inlineProgram inlineAllocation = .ok Stage.lexerImage
  rw [show inlineAllocation = Stage.allocation from Stage.compilation_allocation_plan]
  exact Stage.candidate_compiles
#print axioms recipe_compiles
end SInline
