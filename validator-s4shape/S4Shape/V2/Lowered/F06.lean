import S4Shape.V2.Snapshots
import S4Shape.V2.Lowered.F05

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLowered06 : BuildState := shape_lowered% LaserFragment.fn_948 from shapeLowered05.fresh

theorem shapeLowered06_eq :
    lowerFunctionState compilationProgram checkedAllocation LaserFragment.fn_948 shapeLowered05.fresh = .ok shapeLowered06 := by
  snapshot_rfl

#print axioms shapeLowered06_eq
end S4Shape.V2
