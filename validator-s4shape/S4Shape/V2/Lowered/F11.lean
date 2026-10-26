import S4Shape.V2.Snapshots
import S4Shape.V2.Lowered.F10

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLowered11 : BuildState := shape_lowered% LaserFragment.fn_937 from shapeLowered10.fresh

theorem shapeLowered11_eq :
    lowerFunctionState compilationProgram checkedAllocation LaserFragment.fn_937 shapeLowered10.fresh = .ok shapeLowered11 := by
  snapshot_rfl

#print axioms shapeLowered11_eq
end S4Shape.V2
