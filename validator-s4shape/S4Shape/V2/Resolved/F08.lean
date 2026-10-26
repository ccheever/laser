import S4Shape.V2.Resolved.F07

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions08 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered08.items.reverse shapeLabels07.2)
def shapeResolvedNodes08 : List NodeBoundary := resolved_nodes%
  (shapeLowered08.nodes.reverse.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_943
def shapeResolvedCalls08 : List CallBoundary := resolved_calls%
  (shapeLowered08.calls.reverse.mapM (resolveCall shapeLabels17.1)) from LaserFragment.fn_943

theorem shapeResolvedInstructions08_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered08.items.reverse shapeLabels07.2 =
      .ok shapeResolvedInstructions08 := by snapshot_rfl

theorem shapeResolvedNodes08_eq :
    shapeLowered08.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes08 := by snapshot_rfl

theorem shapeResolvedCalls08_eq :
    shapeLowered08.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls08 := by snapshot_rfl

theorem shapeByteStep08 : shapeLabels07.2 + itemBytes shapeLowered08.items.reverse = shapeLabels08.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions08_eq
#print axioms shapeResolvedNodes08_eq
end S4Shape.V2
