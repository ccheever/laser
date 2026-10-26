import S4Homes.Recipe.R1.Labelled.F12

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels13 : Labels × Nat := labels% (gatherLabels lexerLowered13.items.reverse lexerLabels12.2 lexerLabels12.1)

theorem lexerLabels13_eq : gatherLabels lexerLowered13.items.reverse lexerLabels12.2 lexerLabels12.1 = .ok lexerLabels13 := by
  snapshot_rfl

#print axioms lexerLabels13_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
