import S4Homes.Recipe.R1.Labelled.F13

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels14 : Labels × Nat := labels% (gatherLabels lexerLowered14.items.reverse lexerLabels13.2 lexerLabels13.1)

theorem lexerLabels14_eq : gatherLabels lexerLowered14.items.reverse lexerLabels13.2 lexerLabels13.1 = .ok lexerLabels14 := by
  snapshot_rfl

#print axioms lexerLabels14_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
