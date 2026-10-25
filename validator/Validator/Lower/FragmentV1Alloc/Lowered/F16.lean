import Validator.Lower.FragmentV1Alloc.Snapshots
import Validator.Lower.FragmentV1Alloc.Lowered.F15

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered16 : BuildState := lowered% LaserFragment.fn_951 from lexerLowered15.fresh

theorem lexerLowered16_eq :
    lowerFunctionState lexerS3 lexerAllocation LaserFragment.fn_951 lexerLowered15.fresh = .ok lexerLowered16 := by
  snapshot_rfl

#print axioms lexerLowered16_eq
end Validator.Lower.FragmentV1Alloc
