import S4Shape.V2.Snapshots
import S4Shape.V2.Lowered.F11

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLowered12 : BuildState := shape_lowered% LaserFragment.fn_938 from shapeLowered11.fresh

theorem shapeLowered12_eq :
    lowerFunctionState compilationProgram checkedAllocation LaserFragment.fn_938 shapeLowered11.fresh = .ok shapeLowered12 := by
  snapshot_rfl

#print axioms shapeLowered12_eq
end S4Shape.V2
