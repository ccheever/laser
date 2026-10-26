import S4V2R.Lite.Stage.Snapshots
import S4V2R.Lite.Stage.Lowered.F04

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered05 : BuildState := liter_lowered% LaserFragment.fn_940 from lexerLowered04.fresh

theorem lexerLowered05_eq :
    S4Homes.recipeFunctionState atomicWide program allocation LaserFragment.fn_940 lexerLowered04.fresh = .ok lexerLowered05 := by
  rw [compilation_allocation_plan]
  snapshot_rfl

#print axioms lexerLowered05_eq
end S4V2R.Lite.Stage
