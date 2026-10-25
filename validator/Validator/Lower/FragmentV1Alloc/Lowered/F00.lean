import Validator.Lower.FragmentV1Alloc.Snapshots

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered00 : BuildState := lowered% LaserFragment.fn_935 from 0

theorem lexerLowered00_eq :
    lowerFunctionState lexerS3 lexerAllocation LaserFragment.fn_935 0 = .ok lexerLowered00 := by
  snapshot_rfl

#print axioms lexerLowered00_eq
end Validator.Lower.FragmentV1Alloc
