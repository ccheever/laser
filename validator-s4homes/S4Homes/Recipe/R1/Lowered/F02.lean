import S4Homes.Recipe.R1.Snapshots
import S4Homes.Recipe.R1.Lowered.F01

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered02 : BuildState := recipe_lowered% LaserFragment.fn_942 from lexerLowered01.fresh

theorem lexerLowered02_eq :
    S4Homes.recipeFunctionState atomicWide lexerS3 lexerAllocation LaserFragment.fn_942 lexerLowered01.fresh = .ok lexerLowered02 := by
  snapshot_rfl

#print axioms lexerLowered02_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
