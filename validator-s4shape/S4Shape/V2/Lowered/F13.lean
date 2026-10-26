import S4Shape.V2.Snapshots
import S4Shape.V2.Lowered.F12

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLowered13 : BuildState := shape_lowered% LaserFragment.fn_946 from shapeLowered12.fresh

theorem shapeLowered13_eq :
    lowerFunctionState compilationProgram checkedAllocation LaserFragment.fn_946 shapeLowered12.fresh = .ok shapeLowered13 := by
  snapshot_rfl

#print axioms shapeLowered13_eq
end S4Shape.V2
