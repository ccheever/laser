import S4Shape.V2.Snapshots
import S4Shape.V2.Lowered.F08

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLowered09 : BuildState := shape_lowered% compilationIdent from shapeLowered08.fresh

theorem shapeLowered09_eq :
    lowerFunctionState compilationProgram checkedAllocation compilationIdent shapeLowered08.fresh = .ok shapeLowered09 := by
  snapshot_rfl

#print axioms shapeLowered09_eq
end S4Shape.V2
