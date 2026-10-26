import S4Shape.V2.Labelled.F03

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels04 : Labels × Nat := labels% (gatherLabels shapeLowered04.items.reverse shapeLabels03.2 shapeLabels03.1)

theorem shapeLabels04_eq : gatherLabels shapeLowered04.items.reverse shapeLabels03.2 shapeLabels03.1 = .ok shapeLabels04 := by
  snapshot_rfl

#print axioms shapeLabels04_eq
end S4Shape.V2
