import S4Shape.V2.Labelled.F15

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels16 : Labels × Nat := labels% (gatherLabels shapeLowered16.items.reverse shapeLabels15.2 shapeLabels15.1)

theorem shapeLabels16_eq : gatherLabels shapeLowered16.items.reverse shapeLabels15.2 shapeLabels15.1 = .ok shapeLabels16 := by
  snapshot_rfl

#print axioms shapeLabels16_eq
end S4Shape.V2
