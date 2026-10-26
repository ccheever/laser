import S4Shape.V2.Labelled.F10

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels11 : Labels × Nat := labels% (gatherLabels shapeLowered11.items.reverse shapeLabels10.2 shapeLabels10.1)

theorem shapeLabels11_eq : gatherLabels shapeLowered11.items.reverse shapeLabels10.2 shapeLabels10.1 = .ok shapeLabels11 := by
  snapshot_rfl

#print axioms shapeLabels11_eq
end S4Shape.V2
