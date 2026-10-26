import S4Shape.V2.Labelled.F09

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels10 : Labels × Nat := labels% (gatherLabels shapeLowered10.items.reverse shapeLabels09.2 shapeLabels09.1)

theorem shapeLabels10_eq : gatherLabels shapeLowered10.items.reverse shapeLabels09.2 shapeLabels09.1 = .ok shapeLabels10 := by
  snapshot_rfl

#print axioms shapeLabels10_eq
end S4Shape.V2
