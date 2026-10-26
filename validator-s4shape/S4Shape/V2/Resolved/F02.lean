import S4Shape.V2.Resolved.F01

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions02 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered02.items.reverse shapeLabels01.2)
def shapeResolvedNodes02 : List NodeBoundary := resolved_nodes%
  (shapeLowered02.nodes.reverse.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_942
def shapeResolvedCalls02 : List CallBoundary := resolved_calls%
  (shapeLowered02.calls.reverse.mapM (resolveCall shapeLabels17.1)) from LaserFragment.fn_942

theorem shapeResolvedInstructions02_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered02.items.reverse shapeLabels01.2 =
      .ok shapeResolvedInstructions02 := by snapshot_rfl

theorem shapeResolvedNodes02_eq :
    shapeLowered02.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes02 := by snapshot_rfl

theorem shapeResolvedCalls02_eq :
    shapeLowered02.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls02 := by snapshot_rfl

theorem shapeByteStep02 : shapeLabels01.2 + itemBytes shapeLowered02.items.reverse = shapeLabels02.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions02_eq
#print axioms shapeResolvedNodes02_eq
end S4Shape.V2
