import Validator.Lower.FragmentV1Alloc.ResolutionSnapshot

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels00 : Labels × Nat := labels% (gatherLabels lexerLowered00.items.reverse 0 {})

theorem lexerLabels00_eq : gatherLabels lexerLowered00.items.reverse 0 {} = .ok lexerLabels00 := by
  snapshot_rfl

#print axioms lexerLabels00_eq
end Validator.Lower.FragmentV1Alloc
