import SInline.Stage.Snapshots

-- @ref LLP 0002.003#34-producers — independently kernel-check this function's emitted data.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerLowered00 : BuildState := inline_lowered% SInline.inlineRoot from 0

theorem lexerLowered00_eq :
    S4Homes.recipeFunctionState atomicWide program allocation SInline.inlineRoot 0 = .ok lexerLowered00 := by
  snapshot_rfl

#print axioms lexerLowered00_eq
end SInline.Stage

