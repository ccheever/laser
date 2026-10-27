import SInline.Stage.Labelled.Blocks.F17C01

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerLabelItems1702 : List Encode.Item := lexerLowered17.items.reverse.drop 2048 |>.take 1024
def lexerLabelPart1702 : Labels × Nat := labels% (gatherLabels lexerLabelItems1702 lexerLabelPart1701.2 lexerLabelPart1701.1)
theorem lexerLabelPart1702_eq : gatherLabels lexerLabelItems1702 lexerLabelPart1701.2 lexerLabelPart1701.1 = .ok lexerLabelPart1702 := by snapshot_rfl
end SInline.Stage
