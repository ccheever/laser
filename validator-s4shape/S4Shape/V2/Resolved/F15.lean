import S4Shape.V2.Resolved.F14

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions15 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered15.items.reverse shapeLabels14.2)
def shapeResolvedNodes15 : List NodeBoundary := resolved_nodes%
  (shapeLowered15.nodes.reverse.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_941
def shapeResolvedCalls15 : List CallBoundary := resolved_calls%
  (shapeLowered15.calls.reverse.mapM (resolveCall shapeLabels17.1)) from LaserFragment.fn_941

theorem shapeResolvedInstructions15_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered15.items.reverse shapeLabels14.2 =
      .ok shapeResolvedInstructions15 := by snapshot_rfl

theorem shapeResolvedNodes15_eq :
    shapeLowered15.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes15 := by snapshot_rfl

theorem shapeResolvedCalls15_eq :
    shapeLowered15.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls15 := by snapshot_rfl

theorem shapeByteStep15 : shapeLabels14.2 + itemBytes shapeLowered15.items.reverse = shapeLabels15.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions15_eq
#print axioms shapeResolvedNodes15_eq
end S4Shape.V2
