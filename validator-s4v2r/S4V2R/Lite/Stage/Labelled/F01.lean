import S4V2R.Lite.Stage.Labelled.F00

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels01 : Labels × Nat := labels% (gatherLabels lexerLowered01.items.reverse lexerLabels00.2 lexerLabels00.1)

theorem lexerLabels01_eq : gatherLabels lexerLowered01.items.reverse lexerLabels00.2 lexerLabels00.1 = .ok lexerLabels01 := by
  snapshot_rfl

#print axioms lexerLabels01_eq
end S4V2R.Lite.Stage
