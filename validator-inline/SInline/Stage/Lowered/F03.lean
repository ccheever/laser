import SInline.Stage.Snapshots
import SInline.Stage.Lowered.F02

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered03 : BuildState := inline_lowered% LaserFragment.fn_944 from lexerLowered02.fresh

theorem lexerLowered03_eq :
    S4Homes.recipeFunctionState atomicWide program allocation LaserFragment.fn_944 lexerLowered02.fresh = .ok lexerLowered03 := by
  snapshot_rfl

#print axioms lexerLowered03_eq
end SInline.Stage
