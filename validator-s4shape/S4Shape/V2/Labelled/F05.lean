import S4Shape.V2.Labelled.F04

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels05 : Labels × Nat := labels% (gatherLabels shapeLowered05.items.reverse shapeLabels04.2 shapeLabels04.1)

theorem shapeLabels05_eq : gatherLabels shapeLowered05.items.reverse shapeLabels04.2 shapeLabels04.1 = .ok shapeLabels05 := by
  snapshot_rfl

#print axioms shapeLabels05_eq
end S4Shape.V2
