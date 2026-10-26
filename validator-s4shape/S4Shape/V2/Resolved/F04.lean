import S4Shape.V2.Resolved.F03

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions04 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered04.items.reverse shapeLabels03.2)
def shapeResolvedNodes04 : List NodeBoundary := resolved_nodes%
  (shapeLowered04.nodes.reverse.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_939
def shapeResolvedCalls04 : List CallBoundary := resolved_calls%
  (shapeLowered04.calls.reverse.mapM (resolveCall shapeLabels17.1)) from LaserFragment.fn_939

theorem shapeResolvedInstructions04_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered04.items.reverse shapeLabels03.2 =
      .ok shapeResolvedInstructions04 := by snapshot_rfl

theorem shapeResolvedNodes04_eq :
    shapeLowered04.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes04 := by snapshot_rfl

theorem shapeResolvedCalls04_eq :
    shapeLowered04.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls04 := by snapshot_rfl

theorem shapeByteStep04 : shapeLabels03.2 + itemBytes shapeLowered04.items.reverse = shapeLabels04.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions04_eq
#print axioms shapeResolvedNodes04_eq
end S4Shape.V2
