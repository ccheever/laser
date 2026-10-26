import S4V2R.Lite.Stage.Labelled.F01

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels02 : Labels × Nat := labels% (gatherLabels lexerLowered02.items.reverse lexerLabels01.2 lexerLabels01.1)

theorem lexerLabels02_eq : gatherLabels lexerLowered02.items.reverse lexerLabels01.2 lexerLabels01.1 = .ok lexerLabels02 := by
  snapshot_rfl

#print axioms lexerLabels02_eq
end S4V2R.Lite.Stage
