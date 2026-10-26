import S4Shape.V2.Snapshots
import S4Shape.V2.Lowered.F04

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLowered05 : BuildState := shape_lowered% LaserFragment.fn_940 from shapeLowered04.fresh

theorem shapeLowered05_eq :
    lowerFunctionState compilationProgram checkedAllocation LaserFragment.fn_940 shapeLowered04.fresh = .ok shapeLowered05 := by
  snapshot_rfl

#print axioms shapeLowered05_eq
end S4Shape.V2
