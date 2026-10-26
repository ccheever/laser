import S4Shape.V2.Snapshots
import S4Shape.V2.Lowered.F03

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLowered04 : BuildState := shape_lowered% LaserFragment.fn_939 from shapeLowered03.fresh

theorem shapeLowered04_eq :
    lowerFunctionState compilationProgram checkedAllocation LaserFragment.fn_939 shapeLowered03.fresh = .ok shapeLowered04 := by
  snapshot_rfl

#print axioms shapeLowered04_eq
end S4Shape.V2
