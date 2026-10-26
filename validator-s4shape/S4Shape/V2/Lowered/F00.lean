import S4Shape.V2.Snapshots

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLowered00 : BuildState := shape_lowered% compilationRoot from 0

theorem shapeLowered00_eq :
    lowerFunctionState compilationProgram checkedAllocation compilationRoot 0 = .ok shapeLowered00 := by
  snapshot_rfl

#print axioms shapeLowered00_eq
end S4Shape.V2
