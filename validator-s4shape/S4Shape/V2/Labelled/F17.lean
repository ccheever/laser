import S4Shape.V2.Labelled.F16

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels17 : Labels × Nat := labels% (gatherLabels shapeLowered17.items.reverse shapeLabels16.2 shapeLabels16.1)

theorem shapeLabels17_eq : gatherLabels shapeLowered17.items.reverse shapeLabels16.2 shapeLabels16.1 = .ok shapeLabels17 := by
  snapshot_rfl

#print axioms shapeLabels17_eq
end S4Shape.V2
