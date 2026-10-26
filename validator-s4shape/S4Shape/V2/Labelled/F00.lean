import S4Shape.V2.ResolutionSnapshot

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels00 : Labels × Nat := labels% (gatherLabels shapeLowered00.items.reverse 0 {})

theorem shapeLabels00_eq : gatherLabels shapeLowered00.items.reverse 0 {} = .ok shapeLabels00 := by
  snapshot_rfl

#print axioms shapeLabels00_eq
end S4Shape.V2
