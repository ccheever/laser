import Validator.Lower.FragmentV1Alloc.Snapshots
import Validator.Lower.FragmentV1Alloc.Lowered.F05

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered06 : BuildState := lowered% LaserFragment.fn_948 from lexerLowered05.fresh

theorem lexerLowered06_eq :
    lowerFunctionState lexerS3 lexerAllocation LaserFragment.fn_948 lexerLowered05.fresh = .ok lexerLowered06 := by
  snapshot_rfl

#print axioms lexerLowered06_eq
end Validator.Lower.FragmentV1Alloc
