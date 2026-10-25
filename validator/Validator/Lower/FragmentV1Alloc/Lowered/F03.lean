import Validator.Lower.FragmentV1Alloc.Snapshots
import Validator.Lower.FragmentV1Alloc.Lowered.F02

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered03 : BuildState := lowered% LaserFragment.fn_944 from lexerLowered02.fresh

theorem lexerLowered03_eq :
    lowerFunctionState lexerS3 lexerAllocation LaserFragment.fn_944 lexerLowered02.fresh = .ok lexerLowered03 := by
  snapshot_rfl

#print axioms lexerLowered03_eq
end Validator.Lower.FragmentV1Alloc
