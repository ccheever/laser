import S4Shape.V2.Labelled.F06

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels07 : Labels × Nat := labels% (gatherLabels shapeLowered07.items.reverse shapeLabels06.2 shapeLabels06.1)

theorem shapeLabels07_eq : gatherLabels shapeLowered07.items.reverse shapeLabels06.2 shapeLabels06.1 = .ok shapeLabels07 := by
  snapshot_rfl

#print axioms shapeLabels07_eq
end S4Shape.V2
