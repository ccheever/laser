import S4Shape.V2.Labelled.F08

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeLabels09 : Labels × Nat := labels% (gatherLabels shapeLowered09.items.reverse shapeLabels08.2 shapeLabels08.1)

theorem shapeLabels09_eq : gatherLabels shapeLowered09.items.reverse shapeLabels08.2 shapeLabels08.1 = .ok shapeLabels09 := by
  snapshot_rfl

#print axioms shapeLabels09_eq
end S4Shape.V2
