import S4Shape.V2.Resolved.Blocks.F17C07

-- @ref LLP 0002.003#34-producers — compose bounded resolution checks for this function.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions17 : List Arm64.Instr :=
  shapeResolvedChunk1700 ++ (shapeResolvedChunk1701 ++ (shapeResolvedChunk1702 ++ (shapeResolvedChunk1703 ++ (shapeResolvedChunk1704 ++ (shapeResolvedChunk1705 ++ (shapeResolvedChunk1706 ++ (shapeResolvedChunk1707 ++ ([]))))))))
def shapeResolvedNodes17 : List NodeBoundary :=
  shapeResolvedNodeChunk1700 ++ (shapeResolvedNodeChunk1701 ++ (shapeResolvedNodeChunk1702 ++ (shapeResolvedNodeChunk1703 ++ (shapeResolvedNodeChunk1704 ++ (shapeResolvedNodeChunk1705 ++ (shapeResolvedNodeChunk1706 ++ (shapeResolvedNodeChunk1707 ++ ([]))))))))
def shapeResolvedCalls17 : List CallBoundary := resolved_calls%
  (shapeLowered17.calls.reverse.mapM (resolveCall shapeLabels17.1)) from compilationScan

theorem shapeItemChunks17 : shapeLowered17.items.reverse =
  shapeItemChunk1700 ++ (shapeItemChunk1701 ++ (shapeItemChunk1702 ++ (shapeItemChunk1703 ++ (shapeItemChunk1704 ++ (shapeItemChunk1705 ++ (shapeItemChunk1706 ++ (shapeItemChunk1707 ++ ([])))))))) := by snapshot_rfl

theorem shapeNodeChunks17 : shapeLowered17.nodes.reverse =
  shapeNodeChunk1700 ++ (shapeNodeChunk1701 ++ (shapeNodeChunk1702 ++ (shapeNodeChunk1703 ++ (shapeNodeChunk1704 ++ (shapeNodeChunk1705 ++ (shapeNodeChunk1706 ++ (shapeNodeChunk1707 ++ ([])))))))) := by snapshot_rfl

theorem shapeResolvedInstructions17_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered17.items.reverse shapeLabels16.2 =
      .ok shapeResolvedInstructions17 := by
  rewrite [shapeItemChunks17]
  change resolveItems shapeLabels17.1 shapeAllLabels.1 _ shapePC1700 = _
  rewrite [resolveItems_append_ok shapeResolvedChunk1700_eq, shapePCStep1700,
    resolveItems_append_ok shapeResolvedChunk1701_eq, shapePCStep1701,
    resolveItems_append_ok shapeResolvedChunk1702_eq, shapePCStep1702,
    resolveItems_append_ok shapeResolvedChunk1703_eq, shapePCStep1703,
    resolveItems_append_ok shapeResolvedChunk1704_eq, shapePCStep1704,
    resolveItems_append_ok shapeResolvedChunk1705_eq, shapePCStep1705,
    resolveItems_append_ok shapeResolvedChunk1706_eq, shapePCStep1706,
    resolveItems_append_ok shapeResolvedChunk1707_eq]
  rfl

theorem shapeResolvedNodes17_eq :
    shapeLowered17.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes17 := by
  rewrite [shapeNodeChunks17]
  rewrite [mapM_append_ok shapeResolvedNodeChunk1700_eq,
    mapM_append_ok shapeResolvedNodeChunk1701_eq,
    mapM_append_ok shapeResolvedNodeChunk1702_eq,
    mapM_append_ok shapeResolvedNodeChunk1703_eq,
    mapM_append_ok shapeResolvedNodeChunk1704_eq,
    mapM_append_ok shapeResolvedNodeChunk1705_eq,
    mapM_append_ok shapeResolvedNodeChunk1706_eq,
    mapM_append_ok shapeResolvedNodeChunk1707_eq]
  rfl

theorem shapeResolvedCalls17_eq :
    shapeLowered17.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls17 := by snapshot_rfl

theorem shapeByteStep17 : shapeLabels16.2 + itemBytes shapeLowered17.items.reverse = shapeLabels17.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions17_eq
#print axioms shapeResolvedNodes17_eq
end S4Shape.V2
