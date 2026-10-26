import S4Shape.V2.Resolved.F13

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions14 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered14.items.reverse shapeLabels13.2)
def shapeResolvedNodes14 : List NodeBoundary := resolved_nodes%
  (shapeLowered14.nodes.reverse.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_947
def shapeResolvedCalls14 : List CallBoundary := resolved_calls%
  (shapeLowered14.calls.reverse.mapM (resolveCall shapeLabels17.1)) from LaserFragment.fn_947

theorem shapeResolvedInstructions14_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered14.items.reverse shapeLabels13.2 =
      .ok shapeResolvedInstructions14 := by snapshot_rfl

theorem shapeResolvedNodes14_eq :
    shapeLowered14.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes14 := by snapshot_rfl

theorem shapeResolvedCalls14_eq :
    shapeLowered14.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls14 := by snapshot_rfl

theorem shapeByteStep14 : shapeLabels13.2 + itemBytes shapeLowered14.items.reverse = shapeLabels14.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions14_eq
#print axioms shapeResolvedNodes14_eq
end S4Shape.V2
