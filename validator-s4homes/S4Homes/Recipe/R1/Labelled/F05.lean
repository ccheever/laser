import S4Homes.Recipe.R1.Labelled.F04

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels05 : Labels × Nat := labels% (gatherLabels lexerLowered05.items.reverse lexerLabels04.2 lexerLabels04.1)

theorem lexerLabels05_eq : gatherLabels lexerLowered05.items.reverse lexerLabels04.2 lexerLabels04.1 = .ok lexerLabels05 := by
  snapshot_rfl

#print axioms lexerLabels05_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
