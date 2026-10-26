import S4Homes.Recipe.R1.Labelled.F03

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels04 : Labels × Nat := labels% (gatherLabels lexerLowered04.items.reverse lexerLabels03.2 lexerLabels03.1)

theorem lexerLabels04_eq : gatherLabels lexerLowered04.items.reverse lexerLabels03.2 lexerLabels03.1 = .ok lexerLabels04 := by
  snapshot_rfl

#print axioms lexerLabels04_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
