import S4Shape.V2.Resolved.Blocks.F00C05

-- @ref LLP 0002.003#34-producers — compose bounded resolution checks for this function.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions00 : List Arm64.Instr :=
  shapeResolvedChunk0000 ++ (shapeResolvedChunk0001 ++ (shapeResolvedChunk0002 ++ (shapeResolvedChunk0003 ++ (shapeResolvedChunk0004 ++ (shapeResolvedChunk0005 ++ ([]))))))
def shapeResolvedNodes00 : List NodeBoundary :=
  shapeResolvedNodeChunk0000 ++ (shapeResolvedNodeChunk0001 ++ (shapeResolvedNodeChunk0002 ++ (shapeResolvedNodeChunk0003 ++ (shapeResolvedNodeChunk0004 ++ (shapeResolvedNodeChunk0005 ++ ([]))))))
def shapeResolvedCalls00 : List CallBoundary := resolved_calls%
  (shapeLowered00.calls.reverse.mapM (resolveCall shapeLabels17.1)) from compilationRoot

theorem shapeItemChunks00 : shapeLowered00.items.reverse =
  shapeItemChunk0000 ++ (shapeItemChunk0001 ++ (shapeItemChunk0002 ++ (shapeItemChunk0003 ++ (shapeItemChunk0004 ++ (shapeItemChunk0005 ++ ([])))))) := by snapshot_rfl

theorem shapeNodeChunks00 : shapeLowered00.nodes.reverse =
  shapeNodeChunk0000 ++ (shapeNodeChunk0001 ++ (shapeNodeChunk0002 ++ (shapeNodeChunk0003 ++ (shapeNodeChunk0004 ++ (shapeNodeChunk0005 ++ ([])))))) := by snapshot_rfl

theorem shapeResolvedInstructions00_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered00.items.reverse 0 =
      .ok shapeResolvedInstructions00 := by
  rewrite [shapeItemChunks00]
  change resolveItems shapeLabels17.1 shapeAllLabels.1 _ shapePC0000 = _
  rewrite [resolveItems_append_ok shapeResolvedChunk0000_eq, shapePCStep0000,
    resolveItems_append_ok shapeResolvedChunk0001_eq, shapePCStep0001,
    resolveItems_append_ok shapeResolvedChunk0002_eq, shapePCStep0002,
    resolveItems_append_ok shapeResolvedChunk0003_eq, shapePCStep0003,
    resolveItems_append_ok shapeResolvedChunk0004_eq, shapePCStep0004,
    resolveItems_append_ok shapeResolvedChunk0005_eq]
  rfl

theorem shapeResolvedNodes00_eq :
    shapeLowered00.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes00 := by
  rewrite [shapeNodeChunks00]
  rewrite [mapM_append_ok shapeResolvedNodeChunk0000_eq,
    mapM_append_ok shapeResolvedNodeChunk0001_eq,
    mapM_append_ok shapeResolvedNodeChunk0002_eq,
    mapM_append_ok shapeResolvedNodeChunk0003_eq,
    mapM_append_ok shapeResolvedNodeChunk0004_eq,
    mapM_append_ok shapeResolvedNodeChunk0005_eq]
  rfl

theorem shapeResolvedCalls00_eq :
    shapeLowered00.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls00 := by snapshot_rfl

theorem shapeByteStep00 : 0 + itemBytes shapeLowered00.items.reverse = shapeLabels00.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions00_eq
#print axioms shapeResolvedNodes00_eq
end S4Shape.V2
