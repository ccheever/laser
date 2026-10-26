import S4V2R.Lite.Stage.Snapshots
import S4V2R.Lite.Stage.Lowered.F06

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered07 : BuildState := liter_lowered% S4Shape.V2.compilationEmit from lexerLowered06.fresh

theorem lexerLowered07_eq :
    S4Homes.recipeFunctionState atomicWide program allocation S4Shape.V2.compilationEmit lexerLowered06.fresh = .ok lexerLowered07 := by
  rw [compilation_allocation_plan]
  snapshot_rfl

#print axioms lexerLowered07_eq
end S4V2R.Lite.Stage
