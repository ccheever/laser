import S4Homes.Recipe.R1.Labelled.F09

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels10 : Labels × Nat := labels% (gatherLabels lexerLowered10.items.reverse lexerLabels09.2 lexerLabels09.1)

theorem lexerLabels10_eq : gatherLabels lexerLowered10.items.reverse lexerLabels09.2 lexerLabels09.1 = .ok lexerLabels10 := by
  snapshot_rfl

#print axioms lexerLabels10_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
