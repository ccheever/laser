import Validator.Lower.FragmentV1Alloc.Snapshots
import Validator.Lower.FragmentV1Alloc.Lowered.F00

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered01 : BuildState := lowered% LaserFragment.fn_950 from lexerLowered00.fresh

theorem lexerLowered01_eq :
    lowerFunctionState lexerS3 lexerAllocation LaserFragment.fn_950 lexerLowered00.fresh = .ok lexerLowered01 := by
  snapshot_rfl

#print axioms lexerLowered01_eq
end Validator.Lower.FragmentV1Alloc
