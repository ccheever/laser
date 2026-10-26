import S4V2R.Lite.Stage.Labelled.F06

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels07 : Labels × Nat := labels% (gatherLabels lexerLowered07.items.reverse lexerLabels06.2 lexerLabels06.1)

theorem lexerLabels07_eq : gatherLabels lexerLowered07.items.reverse lexerLabels06.2 lexerLabels06.1 = .ok lexerLabels07 := by
  snapshot_rfl

#print axioms lexerLabels07_eq
end S4V2R.Lite.Stage
