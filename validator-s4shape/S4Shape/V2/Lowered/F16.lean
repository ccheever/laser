import S4Shape.V2.Snapshots
import S4Shape.V2.Lowered.F15

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLowered16 : BuildState := shape_lowered% LaserFragment.fn_951 from shapeLowered15.fresh

theorem shapeLowered16_eq :
    lowerFunctionState compilationProgram checkedAllocation LaserFragment.fn_951 shapeLowered15.fresh = .ok shapeLowered16 := by
  snapshot_rfl

#print axioms shapeLowered16_eq
end S4Shape.V2
