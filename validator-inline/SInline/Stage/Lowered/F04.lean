import SInline.Stage.Snapshots
import SInline.Stage.Lowered.F03

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered04 : BuildState := inline_lowered% LaserFragment.fn_939 from lexerLowered03.fresh

theorem lexerLowered04_eq :
    S4Homes.recipeFunctionState atomicWide program allocation LaserFragment.fn_939 lexerLowered03.fresh = .ok lexerLowered04 := by
  snapshot_rfl

#print axioms lexerLowered04_eq
end SInline.Stage
