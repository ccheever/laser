import S4V2R.V2.Stage.Labelled.F16

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4V2R.V2.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels17 : Labels × Nat := labels% (gatherLabels lexerLowered17.items.reverse lexerLabels16.2 lexerLabels16.1)

theorem lexerLabels17_eq : gatherLabels lexerLowered17.items.reverse lexerLabels16.2 lexerLabels16.1 = .ok lexerLabels17 := by
  snapshot_rfl

#print axioms lexerLabels17_eq
end S4V2R.V2.Stage
