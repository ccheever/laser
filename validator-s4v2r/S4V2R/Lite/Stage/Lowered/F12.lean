import S4V2R.Lite.Stage.Snapshots
import S4V2R.Lite.Stage.Lowered.F11

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered12 : BuildState := liter_lowered% LaserFragment.fn_938 from lexerLowered11.fresh

theorem lexerLowered12_eq :
    S4Homes.recipeFunctionState atomicWide program allocation LaserFragment.fn_938 lexerLowered11.fresh = .ok lexerLowered12 := by
  rw [compilation_allocation_plan]
  snapshot_rfl

#print axioms lexerLowered12_eq
end S4V2R.Lite.Stage
