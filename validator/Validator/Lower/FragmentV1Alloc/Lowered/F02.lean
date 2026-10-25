import Validator.Lower.FragmentV1Alloc.Snapshots
import Validator.Lower.FragmentV1Alloc.Lowered.F01

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered02 : BuildState := lowered% LaserFragment.fn_942 from lexerLowered01.fresh

theorem lexerLowered02_eq :
    lowerFunctionState lexerS3 lexerAllocation LaserFragment.fn_942 lexerLowered01.fresh = .ok lexerLowered02 := by
  snapshot_rfl

#print axioms lexerLowered02_eq
end Validator.Lower.FragmentV1Alloc
