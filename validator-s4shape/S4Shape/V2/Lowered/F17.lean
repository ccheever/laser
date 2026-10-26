import S4Shape.V2.Snapshots
import S4Shape.V2.Lowered.F16

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLowered17 : BuildState := shape_lowered% compilationScan from shapeLowered16.fresh

theorem shapeLowered17_eq :
    lowerFunctionState compilationProgram checkedAllocation compilationScan shapeLowered16.fresh = .ok shapeLowered17 := by
  snapshot_rfl

#print axioms shapeLowered17_eq
end S4Shape.V2
