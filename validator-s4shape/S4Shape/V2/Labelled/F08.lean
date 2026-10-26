import S4Shape.V2.Labelled.F07

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels08 : Labels × Nat := labels% (gatherLabels shapeLowered08.items.reverse shapeLabels07.2 shapeLabels07.1)

theorem shapeLabels08_eq : gatherLabels shapeLowered08.items.reverse shapeLabels07.2 shapeLabels07.1 = .ok shapeLabels08 := by
  snapshot_rfl

#print axioms shapeLabels08_eq
end S4Shape.V2
