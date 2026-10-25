import Validator.Lower.FragmentV1Alloc.Labelled.F10

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels11 : Labels × Nat := labels% (gatherLabels lexerLowered11.items.reverse lexerLabels10.2 lexerLabels10.1)

theorem lexerLabels11_eq : gatherLabels lexerLowered11.items.reverse lexerLabels10.2 lexerLabels10.1 = .ok lexerLabels11 := by
  snapshot_rfl

#print axioms lexerLabels11_eq
end Validator.Lower.FragmentV1Alloc
