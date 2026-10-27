import SInline.Stage.Labelled.Blocks.F17C02

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerLabelItems1703 : List Encode.Item := lexerLowered17.items.reverse.drop 3072 |>.take 1024
def lexerLabelPart1703 : Labels × Nat := labels% (gatherLabels lexerLabelItems1703 lexerLabelPart1702.2 lexerLabelPart1702.1)
theorem lexerLabelPart1703_eq : gatherLabels lexerLabelItems1703 lexerLabelPart1702.2 lexerLabelPart1702.1 = .ok lexerLabelPart1703 := by snapshot_rfl
end SInline.Stage
