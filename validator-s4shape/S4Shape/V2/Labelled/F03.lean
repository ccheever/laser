import S4Shape.V2.Labelled.F02

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels03 : Labels × Nat := labels% (gatherLabels shapeLowered03.items.reverse shapeLabels02.2 shapeLabels02.1)

theorem shapeLabels03_eq : gatherLabels shapeLowered03.items.reverse shapeLabels02.2 shapeLabels02.1 = .ok shapeLabels03 := by
  snapshot_rfl

#print axioms shapeLabels03_eq
end S4Shape.V2
