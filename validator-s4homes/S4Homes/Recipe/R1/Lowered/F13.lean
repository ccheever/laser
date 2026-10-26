import S4Homes.Recipe.R1.Snapshots
import S4Homes.Recipe.R1.Lowered.F12

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered13 : BuildState := recipe_lowered% LaserFragment.fn_946 from lexerLowered12.fresh

theorem lexerLowered13_eq :
    S4Homes.recipeFunctionState atomicWide lexerS3 lexerAllocation LaserFragment.fn_946 lexerLowered12.fresh = .ok lexerLowered13 := by
  snapshot_rfl

#print axioms lexerLowered13_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
