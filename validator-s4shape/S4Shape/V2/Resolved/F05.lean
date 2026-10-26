import S4Shape.V2.Resolved.F04

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions05 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered05.items.reverse shapeLabels04.2)
def shapeResolvedNodes05 : List NodeBoundary := resolved_nodes%
  (shapeLowered05.nodes.reverse.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_940
def shapeResolvedCalls05 : List CallBoundary := resolved_calls%
  (shapeLowered05.calls.reverse.mapM (resolveCall shapeLabels17.1)) from LaserFragment.fn_940

theorem shapeResolvedInstructions05_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered05.items.reverse shapeLabels04.2 =
      .ok shapeResolvedInstructions05 := by snapshot_rfl

theorem shapeResolvedNodes05_eq :
    shapeLowered05.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes05 := by snapshot_rfl

theorem shapeResolvedCalls05_eq :
    shapeLowered05.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls05 := by snapshot_rfl

theorem shapeByteStep05 : shapeLabels04.2 + itemBytes shapeLowered05.items.reverse = shapeLabels05.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions05_eq
#print axioms shapeResolvedNodes05_eq
end S4Shape.V2
