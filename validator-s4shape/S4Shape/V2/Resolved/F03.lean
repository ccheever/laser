import S4Shape.V2.Resolved.F02

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions03 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered03.items.reverse shapeLabels02.2)
def shapeResolvedNodes03 : List NodeBoundary := resolved_nodes%
  (shapeLowered03.nodes.reverse.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_944
def shapeResolvedCalls03 : List CallBoundary := resolved_calls%
  (shapeLowered03.calls.reverse.mapM (resolveCall shapeLabels17.1)) from LaserFragment.fn_944

theorem shapeResolvedInstructions03_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered03.items.reverse shapeLabels02.2 =
      .ok shapeResolvedInstructions03 := by snapshot_rfl

theorem shapeResolvedNodes03_eq :
    shapeLowered03.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes03 := by snapshot_rfl

theorem shapeResolvedCalls03_eq :
    shapeLowered03.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls03 := by snapshot_rfl

theorem shapeByteStep03 : shapeLabels02.2 + itemBytes shapeLowered03.items.reverse = shapeLabels03.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions03_eq
#print axioms shapeResolvedNodes03_eq
end S4Shape.V2
