import S4V2R.V2.Stage.Snapshots

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4V2R.V2.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered00 : BuildState := v2r_lowered% S4Shape.V2.compilationRoot from 0

theorem lexerLowered00_eq :
    S4Homes.recipeFunctionState atomicWide program allocation S4Shape.V2.compilationRoot 0 = .ok lexerLowered00 := by
  snapshot_rfl

#print axioms lexerLowered00_eq
end S4V2R.V2.Stage

