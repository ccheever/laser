import S4Homes.Recipe.R1.Labelled.F07

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels08 : Labels × Nat := labels% (gatherLabels lexerLowered08.items.reverse lexerLabels07.2 lexerLabels07.1)

theorem lexerLabels08_eq : gatherLabels lexerLowered08.items.reverse lexerLabels07.2 lexerLabels07.1 = .ok lexerLabels08 := by
  snapshot_rfl

#print axioms lexerLabels08_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
