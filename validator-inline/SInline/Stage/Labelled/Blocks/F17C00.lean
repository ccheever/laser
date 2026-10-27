import SInline.Stage.Labelled.F16
import S4Homes.R1.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerLabelItems1700 : List Encode.Item := lexerLowered17.items.reverse.drop 0 |>.take 1024
def lexerLabelPart1700 : Labels × Nat := labels% (gatherLabels lexerLabelItems1700 lexerLabels16.2 lexerLabels16.1)
theorem lexerLabelPart1700_eq : gatherLabels lexerLabelItems1700 lexerLabels16.2 lexerLabels16.1 = .ok lexerLabelPart1700 := by snapshot_rfl
end SInline.Stage
