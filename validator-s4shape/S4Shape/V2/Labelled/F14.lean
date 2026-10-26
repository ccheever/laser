import S4Shape.V2.Labelled.F13

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels14 : Labels × Nat := labels% (gatherLabels shapeLowered14.items.reverse shapeLabels13.2 shapeLabels13.1)

theorem shapeLabels14_eq : gatherLabels shapeLowered14.items.reverse shapeLabels13.2 shapeLabels13.1 = .ok shapeLabels14 := by
  snapshot_rfl

#print axioms shapeLabels14_eq
end S4Shape.V2
