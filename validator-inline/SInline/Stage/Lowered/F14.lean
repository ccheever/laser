import SInline.Stage.Snapshots
import SInline.Stage.Lowered.F13

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered14 : BuildState := inline_lowered% LaserFragment.fn_947 from lexerLowered13.fresh

theorem lexerLowered14_eq :
    S4Homes.recipeFunctionState atomicWide program allocation LaserFragment.fn_947 lexerLowered13.fresh = .ok lexerLowered14 := by
  snapshot_rfl

#print axioms lexerLowered14_eq
end SInline.Stage
