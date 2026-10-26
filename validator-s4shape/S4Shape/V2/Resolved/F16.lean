import S4Shape.V2.Resolved.F15

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions16 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered16.items.reverse shapeLabels15.2)
def shapeResolvedNodes16 : List NodeBoundary := resolved_nodes%
  (shapeLowered16.nodes.reverse.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_951
def shapeResolvedCalls16 : List CallBoundary := resolved_calls%
  (shapeLowered16.calls.reverse.mapM (resolveCall shapeLabels17.1)) from LaserFragment.fn_951

theorem shapeResolvedInstructions16_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered16.items.reverse shapeLabels15.2 =
      .ok shapeResolvedInstructions16 := by snapshot_rfl

theorem shapeResolvedNodes16_eq :
    shapeLowered16.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes16 := by snapshot_rfl

theorem shapeResolvedCalls16_eq :
    shapeLowered16.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls16 := by snapshot_rfl

theorem shapeByteStep16 : shapeLabels15.2 + itemBytes shapeLowered16.items.reverse = shapeLabels16.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions16_eq
#print axioms shapeResolvedNodes16_eq
end S4Shape.V2
