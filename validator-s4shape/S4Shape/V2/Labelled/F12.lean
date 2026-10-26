import S4Shape.V2.Labelled.F11

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels12 : Labels × Nat := labels% (gatherLabels shapeLowered12.items.reverse shapeLabels11.2 shapeLabels11.1)

theorem shapeLabels12_eq : gatherLabels shapeLowered12.items.reverse shapeLabels11.2 shapeLabels11.1 = .ok shapeLabels12 := by
  snapshot_rfl

#print axioms shapeLabels12_eq
end S4Shape.V2
