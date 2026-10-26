import S4V2R.Lite.Stage.Labelled.F08

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels09 : Labels × Nat := labels% (gatherLabels lexerLowered09.items.reverse lexerLabels08.2 lexerLabels08.1)

theorem lexerLabels09_eq : gatherLabels lexerLowered09.items.reverse lexerLabels08.2 lexerLabels08.1 = .ok lexerLabels09 := by
  snapshot_rfl

#print axioms lexerLabels09_eq
end S4V2R.Lite.Stage
