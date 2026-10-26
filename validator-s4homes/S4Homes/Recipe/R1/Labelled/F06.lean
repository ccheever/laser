import S4Homes.Recipe.R1.Labelled.F05

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels06 : Labels × Nat := labels% (gatherLabels lexerLowered06.items.reverse lexerLabels05.2 lexerLabels05.1)

theorem lexerLabels06_eq : gatherLabels lexerLowered06.items.reverse lexerLabels05.2 lexerLabels05.1 = .ok lexerLabels06 := by
  snapshot_rfl

#print axioms lexerLabels06_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
