import SInline.Stage.Labelled.Blocks.F17C06

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerLabels17 : Labels × Nat := lexerLabelPart1706
theorem lexerLabelItems17_chunks : lexerLowered17.items.reverse = lexerLabelItems1700 ++ (lexerLabelItems1701 ++ (lexerLabelItems1702 ++ (lexerLabelItems1703 ++ (lexerLabelItems1704 ++ (lexerLabelItems1705 ++ (lexerLabelItems1706 ++ ([]))))))) := by snapshot_rfl
theorem lexerLabels17_eq : gatherLabels lexerLowered17.items.reverse lexerLabels16.2 lexerLabels16.1 = .ok lexerLabels17 := by
  rw [lexerLabelItems17_chunks]
  rw [Validator.Lower.FragmentV1.S4Homes.R1.gatherLabels_append_ok lexerLabelPart1700_eq, Validator.Lower.FragmentV1.S4Homes.R1.gatherLabels_append_ok lexerLabelPart1701_eq, Validator.Lower.FragmentV1.S4Homes.R1.gatherLabels_append_ok lexerLabelPart1702_eq, Validator.Lower.FragmentV1.S4Homes.R1.gatherLabels_append_ok lexerLabelPart1703_eq, Validator.Lower.FragmentV1.S4Homes.R1.gatherLabels_append_ok lexerLabelPart1704_eq, Validator.Lower.FragmentV1.S4Homes.R1.gatherLabels_append_ok lexerLabelPart1705_eq, Validator.Lower.FragmentV1.S4Homes.R1.gatherLabels_append_ok lexerLabelPart1706_eq]
  rfl
#print axioms lexerLabels17_eq
end SInline.Stage
