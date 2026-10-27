import SInline.Stage.Labelled.Blocks.F17C05

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerLabelItems1706 : List Encode.Item := lexerLowered17.items.reverse.drop 6144 |>.take 1024
def lexerLabelPart1706 : Labels × Nat := labels% (gatherLabels lexerLabelItems1706 lexerLabelPart1705.2 lexerLabelPart1705.1)
theorem lexerLabelPart1706_eq : gatherLabels lexerLabelItems1706 lexerLabelPart1705.2 lexerLabelPart1705.1 = .ok lexerLabelPart1706 := by snapshot_rfl
end SInline.Stage
