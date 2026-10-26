import S4Shape.V2.Resolved.F10

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions11 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered11.items.reverse shapeLabels10.2)
def shapeResolvedNodes11 : List NodeBoundary := resolved_nodes%
  (shapeLowered11.nodes.reverse.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_937
def shapeResolvedCalls11 : List CallBoundary := resolved_calls%
  (shapeLowered11.calls.reverse.mapM (resolveCall shapeLabels17.1)) from LaserFragment.fn_937

theorem shapeResolvedInstructions11_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered11.items.reverse shapeLabels10.2 =
      .ok shapeResolvedInstructions11 := by snapshot_rfl

theorem shapeResolvedNodes11_eq :
    shapeLowered11.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes11 := by snapshot_rfl

theorem shapeResolvedCalls11_eq :
    shapeLowered11.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls11 := by snapshot_rfl

theorem shapeByteStep11 : shapeLabels10.2 + itemBytes shapeLowered11.items.reverse = shapeLabels11.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions11_eq
#print axioms shapeResolvedNodes11_eq
end S4Shape.V2
