import S4Shape.V2.Labelled.F00

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels01 : Labels × Nat := labels% (gatherLabels shapeLowered01.items.reverse shapeLabels00.2 shapeLabels00.1)

theorem shapeLabels01_eq : gatherLabels shapeLowered01.items.reverse shapeLabels00.2 shapeLabels00.1 = .ok shapeLabels01 := by
  snapshot_rfl

#print axioms shapeLabels01_eq
end S4Shape.V2
