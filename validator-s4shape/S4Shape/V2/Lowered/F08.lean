import S4Shape.V2.Snapshots
import S4Shape.V2.Lowered.F07

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLowered08 : BuildState := shape_lowered% LaserFragment.fn_943 from shapeLowered07.fresh

theorem shapeLowered08_eq :
    lowerFunctionState compilationProgram checkedAllocation LaserFragment.fn_943 shapeLowered07.fresh = .ok shapeLowered08 := by
  snapshot_rfl

#print axioms shapeLowered08_eq
end S4Shape.V2
