import S4Shape.V2.Resolved.F11

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions12 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered12.items.reverse shapeLabels11.2)
def shapeResolvedNodes12 : List NodeBoundary := resolved_nodes%
  (shapeLowered12.nodes.reverse.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_938
def shapeResolvedCalls12 : List CallBoundary := resolved_calls%
  (shapeLowered12.calls.reverse.mapM (resolveCall shapeLabels17.1)) from LaserFragment.fn_938

theorem shapeResolvedInstructions12_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered12.items.reverse shapeLabels11.2 =
      .ok shapeResolvedInstructions12 := by snapshot_rfl

theorem shapeResolvedNodes12_eq :
    shapeLowered12.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes12 := by snapshot_rfl

theorem shapeResolvedCalls12_eq :
    shapeLowered12.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls12 := by snapshot_rfl

theorem shapeByteStep12 : shapeLabels11.2 + itemBytes shapeLowered12.items.reverse = shapeLabels12.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions12_eq
#print axioms shapeResolvedNodes12_eq
end S4Shape.V2
