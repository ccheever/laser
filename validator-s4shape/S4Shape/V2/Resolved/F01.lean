import S4Shape.V2.Resolved.F00

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions01 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered01.items.reverse shapeLabels00.2)
def shapeResolvedNodes01 : List NodeBoundary := resolved_nodes%
  (shapeLowered01.nodes.reverse.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_950
def shapeResolvedCalls01 : List CallBoundary := resolved_calls%
  (shapeLowered01.calls.reverse.mapM (resolveCall shapeLabels17.1)) from LaserFragment.fn_950

theorem shapeResolvedInstructions01_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered01.items.reverse shapeLabels00.2 =
      .ok shapeResolvedInstructions01 := by snapshot_rfl

theorem shapeResolvedNodes01_eq :
    shapeLowered01.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes01 := by snapshot_rfl

theorem shapeResolvedCalls01_eq :
    shapeLowered01.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls01 := by snapshot_rfl

theorem shapeByteStep01 : shapeLabels00.2 + itemBytes shapeLowered01.items.reverse = shapeLabels01.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions01_eq
#print axioms shapeResolvedNodes01_eq
end S4Shape.V2
