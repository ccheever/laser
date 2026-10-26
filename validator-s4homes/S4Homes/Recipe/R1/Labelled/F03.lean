import S4Homes.Recipe.R1.Labelled.F02

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels03 : Labels × Nat := labels% (gatherLabels lexerLowered03.items.reverse lexerLabels02.2 lexerLabels02.1)

theorem lexerLabels03_eq : gatherLabels lexerLowered03.items.reverse lexerLabels02.2 lexerLabels02.1 = .ok lexerLabels03 := by
  snapshot_rfl

#print axioms lexerLabels03_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
