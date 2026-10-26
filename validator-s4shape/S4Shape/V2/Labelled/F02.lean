import S4Shape.V2.Labelled.F01

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels02 : Labels × Nat := labels% (gatherLabels shapeLowered02.items.reverse shapeLabels01.2 shapeLabels01.1)

theorem shapeLabels02_eq : gatherLabels shapeLowered02.items.reverse shapeLabels01.2 shapeLabels01.1 = .ok shapeLabels02 := by
  snapshot_rfl

#print axioms shapeLabels02_eq
end S4Shape.V2
