import S4Shape.V2.Labelled.F05

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels06 : Labels × Nat := labels% (gatherLabels shapeLowered06.items.reverse shapeLabels05.2 shapeLabels05.1)

theorem shapeLabels06_eq : gatherLabels shapeLowered06.items.reverse shapeLabels05.2 shapeLabels05.1 = .ok shapeLabels06 := by
  snapshot_rfl

#print axioms shapeLabels06_eq
end S4Shape.V2
