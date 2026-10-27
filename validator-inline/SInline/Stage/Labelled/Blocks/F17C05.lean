import SInline.Stage.Labelled.Blocks.F17C04

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerLabelItems1705 : List Encode.Item := lexerLowered17.items.reverse.drop 5120 |>.take 1024
def lexerLabelPart1705 : Labels × Nat := labels% (gatherLabels lexerLabelItems1705 lexerLabelPart1704.2 lexerLabelPart1704.1)
theorem lexerLabelPart1705_eq : gatherLabels lexerLabelItems1705 lexerLabelPart1704.2 lexerLabelPart1704.1 = .ok lexerLabelPart1705 := by snapshot_rfl
end SInline.Stage
