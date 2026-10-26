import S4Shape.V2.Resolved.F12

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions13 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered13.items.reverse shapeLabels12.2)
def shapeResolvedNodes13 : List NodeBoundary := resolved_nodes%
  (shapeLowered13.nodes.reverse.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_946
def shapeResolvedCalls13 : List CallBoundary := resolved_calls%
  (shapeLowered13.calls.reverse.mapM (resolveCall shapeLabels17.1)) from LaserFragment.fn_946

theorem shapeResolvedInstructions13_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered13.items.reverse shapeLabels12.2 =
      .ok shapeResolvedInstructions13 := by snapshot_rfl

theorem shapeResolvedNodes13_eq :
    shapeLowered13.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes13 := by snapshot_rfl

theorem shapeResolvedCalls13_eq :
    shapeLowered13.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls13 := by snapshot_rfl

theorem shapeByteStep13 : shapeLabels12.2 + itemBytes shapeLowered13.items.reverse = shapeLabels13.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions13_eq
#print axioms shapeResolvedNodes13_eq
end S4Shape.V2
