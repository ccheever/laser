import S4Shape.V2.Snapshots
import S4Shape.V2.Lowered.F13

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLowered14 : BuildState := shape_lowered% LaserFragment.fn_947 from shapeLowered13.fresh

theorem shapeLowered14_eq :
    lowerFunctionState compilationProgram checkedAllocation LaserFragment.fn_947 shapeLowered13.fresh = .ok shapeLowered14 := by
  snapshot_rfl

#print axioms shapeLowered14_eq
end S4Shape.V2
