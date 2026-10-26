import S4Homes.Recipe.R1.Labelled.F14

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels15 : Labels × Nat := labels% (gatherLabels lexerLowered15.items.reverse lexerLabels14.2 lexerLabels14.1)

theorem lexerLabels15_eq : gatherLabels lexerLowered15.items.reverse lexerLabels14.2 lexerLabels14.1 = .ok lexerLabels15 := by
  snapshot_rfl

#print axioms lexerLabels15_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
