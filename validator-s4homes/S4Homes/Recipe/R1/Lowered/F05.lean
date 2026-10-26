import S4Homes.Recipe.R1.Snapshots
import S4Homes.Recipe.R1.Lowered.F04

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered05 : BuildState := recipe_lowered% LaserFragment.fn_940 from lexerLowered04.fresh

theorem lexerLowered05_eq :
    S4Homes.recipeFunctionState atomicWide lexerS3 lexerAllocation LaserFragment.fn_940 lexerLowered04.fresh = .ok lexerLowered05 := by
  snapshot_rfl

#print axioms lexerLowered05_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
