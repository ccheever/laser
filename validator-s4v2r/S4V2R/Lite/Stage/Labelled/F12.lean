import S4V2R.Lite.Stage.Labelled.F11

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels12 : Labels × Nat := labels% (gatherLabels lexerLowered12.items.reverse lexerLabels11.2 lexerLabels11.1)

theorem lexerLabels12_eq : gatherLabels lexerLowered12.items.reverse lexerLabels11.2 lexerLabels11.1 = .ok lexerLabels12 := by
  snapshot_rfl

#print axioms lexerLabels12_eq
end S4V2R.Lite.Stage
