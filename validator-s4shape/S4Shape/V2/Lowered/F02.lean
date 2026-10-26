import S4Shape.V2.Snapshots
import S4Shape.V2.Lowered.F01

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLowered02 : BuildState := shape_lowered% LaserFragment.fn_942 from shapeLowered01.fresh

theorem shapeLowered02_eq :
    lowerFunctionState compilationProgram checkedAllocation LaserFragment.fn_942 shapeLowered01.fresh = .ok shapeLowered02 := by
  snapshot_rfl

#print axioms shapeLowered02_eq
end S4Shape.V2
