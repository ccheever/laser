import S4Shape.V2.Labelled.F12

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels13 : Labels × Nat := labels% (gatherLabels shapeLowered13.items.reverse shapeLabels12.2 shapeLabels12.1)

theorem shapeLabels13_eq : gatherLabels shapeLowered13.items.reverse shapeLabels12.2 shapeLabels12.1 = .ok shapeLabels13 := by
  snapshot_rfl

#print axioms shapeLabels13_eq
end S4Shape.V2
