import Validator.Lower.FragmentV1Alloc.Snapshots
import Validator.Lower.FragmentV1Alloc.Lowered.F14

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered15 : BuildState := lowered% LaserFragment.fn_941 from lexerLowered14.fresh

theorem lexerLowered15_eq :
    lowerFunctionState lexerS3 lexerAllocation LaserFragment.fn_941 lexerLowered14.fresh = .ok lexerLowered15 := by
  snapshot_rfl

#print axioms lexerLowered15_eq
end Validator.Lower.FragmentV1Alloc
