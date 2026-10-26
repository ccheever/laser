import S4Shape.V2.Labelled.F14

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels15 : Labels × Nat := labels% (gatherLabels shapeLowered15.items.reverse shapeLabels14.2 shapeLabels14.1)

theorem shapeLabels15_eq : gatherLabels shapeLowered15.items.reverse shapeLabels14.2 shapeLabels14.1 = .ok shapeLabels15 := by
  snapshot_rfl

#print axioms shapeLabels15_eq
end S4Shape.V2
