import S4Shape.V2.Snapshots
import S4Shape.V2.Lowered.F14

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLowered15 : BuildState := shape_lowered% LaserFragment.fn_941 from shapeLowered14.fresh

theorem shapeLowered15_eq :
    lowerFunctionState compilationProgram checkedAllocation LaserFragment.fn_941 shapeLowered14.fresh = .ok shapeLowered15 := by
  snapshot_rfl

#print axioms shapeLowered15_eq
end S4Shape.V2
