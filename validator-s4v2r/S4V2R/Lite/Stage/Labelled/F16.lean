import S4V2R.Lite.Stage.Labelled.F15

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels16 : Labels × Nat := labels% (gatherLabels lexerLowered16.items.reverse lexerLabels15.2 lexerLabels15.1)

theorem lexerLabels16_eq : gatherLabels lexerLowered16.items.reverse lexerLabels15.2 lexerLabels15.1 = .ok lexerLabels16 := by
  snapshot_rfl

#print axioms lexerLabels16_eq
end S4V2R.Lite.Stage
