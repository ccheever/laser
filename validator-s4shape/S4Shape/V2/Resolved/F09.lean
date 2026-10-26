import S4Shape.V2.Resolved.F08

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions09 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered09.items.reverse shapeLabels08.2)
def shapeResolvedNodes09 : List NodeBoundary := resolved_nodes%
  (shapeLowered09.nodes.reverse.mapM (resolveNode shapeLabels17.1)) from compilationIdent
def shapeResolvedCalls09 : List CallBoundary := resolved_calls%
  (shapeLowered09.calls.reverse.mapM (resolveCall shapeLabels17.1)) from compilationIdent

theorem shapeResolvedInstructions09_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered09.items.reverse shapeLabels08.2 =
      .ok shapeResolvedInstructions09 := by snapshot_rfl

theorem shapeResolvedNodes09_eq :
    shapeLowered09.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes09 := by snapshot_rfl

theorem shapeResolvedCalls09_eq :
    shapeLowered09.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls09 := by snapshot_rfl

theorem shapeByteStep09 : shapeLabels08.2 + itemBytes shapeLowered09.items.reverse = shapeLabels09.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions09_eq
#print axioms shapeResolvedNodes09_eq
end S4Shape.V2
