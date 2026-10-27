import SInline.Stage.Labelled.Blocks.F17C03

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerLabelItems1704 : List Encode.Item := lexerLowered17.items.reverse.drop 4096 |>.take 1024
def lexerLabelPart1704 : Labels × Nat := labels% (gatherLabels lexerLabelItems1704 lexerLabelPart1703.2 lexerLabelPart1703.1)
theorem lexerLabelPart1704_eq : gatherLabels lexerLabelItems1704 lexerLabelPart1703.2 lexerLabelPart1703.1 = .ok lexerLabelPart1704 := by snapshot_rfl
end SInline.Stage
