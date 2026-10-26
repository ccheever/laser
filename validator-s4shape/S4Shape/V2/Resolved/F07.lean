import S4Shape.V2.Resolved.F06

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions07 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered07.items.reverse shapeLabels06.2)
def shapeResolvedNodes07 : List NodeBoundary := resolved_nodes%
  (shapeLowered07.nodes.reverse.mapM (resolveNode shapeLabels17.1)) from compilationEmit
def shapeResolvedCalls07 : List CallBoundary := resolved_calls%
  (shapeLowered07.calls.reverse.mapM (resolveCall shapeLabels17.1)) from compilationEmit

theorem shapeResolvedInstructions07_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered07.items.reverse shapeLabels06.2 =
      .ok shapeResolvedInstructions07 := by snapshot_rfl

theorem shapeResolvedNodes07_eq :
    shapeLowered07.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes07 := by snapshot_rfl

theorem shapeResolvedCalls07_eq :
    shapeLowered07.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls07 := by snapshot_rfl

theorem shapeByteStep07 : shapeLabels06.2 + itemBytes shapeLowered07.items.reverse = shapeLabels07.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions07_eq
#print axioms shapeResolvedNodes07_eq
end S4Shape.V2
