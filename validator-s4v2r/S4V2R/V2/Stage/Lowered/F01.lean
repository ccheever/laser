import S4V2R.V2.Stage.Snapshots
import S4V2R.V2.Stage.Lowered.F00

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4V2R.V2.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered01 : BuildState := v2r_lowered% LaserFragment.fn_950 from lexerLowered00.fresh

theorem lexerLowered01_eq :
    S4Homes.recipeFunctionState atomicWide program allocation LaserFragment.fn_950 lexerLowered00.fresh = .ok lexerLowered01 := by
  snapshot_rfl

#print axioms lexerLowered01_eq
end S4V2R.V2.Stage
