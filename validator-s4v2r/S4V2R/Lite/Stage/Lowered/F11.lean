import S4V2R.Lite.Stage.Snapshots
import S4V2R.Lite.Stage.Lowered.F10

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered11 : BuildState := liter_lowered% LaserFragment.fn_937 from lexerLowered10.fresh

theorem lexerLowered11_eq :
    S4Homes.recipeFunctionState atomicWide program allocation LaserFragment.fn_937 lexerLowered10.fresh = .ok lexerLowered11 := by
  rw [compilation_allocation_plan]
  snapshot_rfl

#print axioms lexerLowered11_eq
end S4V2R.Lite.Stage
