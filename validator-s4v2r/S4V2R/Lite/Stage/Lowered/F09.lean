import S4V2R.Lite.Stage.Snapshots
import S4V2R.Lite.Stage.Lowered.F08

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered09 : BuildState := liter_lowered% S4Shape.V2.compilationIdent from lexerLowered08.fresh

theorem lexerLowered09_eq :
    S4Homes.recipeFunctionState atomicWide program allocation S4Shape.V2.compilationIdent lexerLowered08.fresh = .ok lexerLowered09 := by
  rw [compilation_allocation_plan]
  snapshot_rfl

#print axioms lexerLowered09_eq
end S4V2R.Lite.Stage
