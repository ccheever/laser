import S4Shape.V2.Resolved.Blocks.F06C04

-- @ref LLP 0002.003#34-producers — compose bounded resolution checks for this function.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions06 : List Arm64.Instr :=
  shapeResolvedChunk0600 ++ (shapeResolvedChunk0601 ++ (shapeResolvedChunk0602 ++ (shapeResolvedChunk0603 ++ (shapeResolvedChunk0604 ++ ([])))))
def shapeResolvedNodes06 : List NodeBoundary :=
  shapeResolvedNodeChunk0600 ++ (shapeResolvedNodeChunk0601 ++ (shapeResolvedNodeChunk0602 ++ (shapeResolvedNodeChunk0603 ++ (shapeResolvedNodeChunk0604 ++ ([])))))
def shapeResolvedCalls06 : List CallBoundary := resolved_calls%
  (shapeLowered06.calls.reverse.mapM (resolveCall shapeLabels17.1)) from LaserFragment.fn_948

theorem shapeItemChunks06 : shapeLowered06.items.reverse =
  shapeItemChunk0600 ++ (shapeItemChunk0601 ++ (shapeItemChunk0602 ++ (shapeItemChunk0603 ++ (shapeItemChunk0604 ++ ([]))))) := by snapshot_rfl

theorem shapeNodeChunks06 : shapeLowered06.nodes.reverse =
  shapeNodeChunk0600 ++ (shapeNodeChunk0601 ++ (shapeNodeChunk0602 ++ (shapeNodeChunk0603 ++ (shapeNodeChunk0604 ++ ([]))))) := by snapshot_rfl

theorem shapeResolvedInstructions06_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered06.items.reverse shapeLabels05.2 =
      .ok shapeResolvedInstructions06 := by
  rewrite [shapeItemChunks06]
  change resolveItems shapeLabels17.1 shapeAllLabels.1 _ shapePC0600 = _
  rewrite [resolveItems_append_ok shapeResolvedChunk0600_eq, shapePCStep0600,
    resolveItems_append_ok shapeResolvedChunk0601_eq, shapePCStep0601,
    resolveItems_append_ok shapeResolvedChunk0602_eq, shapePCStep0602,
    resolveItems_append_ok shapeResolvedChunk0603_eq, shapePCStep0603,
    resolveItems_append_ok shapeResolvedChunk0604_eq]
  rfl

theorem shapeResolvedNodes06_eq :
    shapeLowered06.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes06 := by
  rewrite [shapeNodeChunks06]
  rewrite [mapM_append_ok shapeResolvedNodeChunk0600_eq,
    mapM_append_ok shapeResolvedNodeChunk0601_eq,
    mapM_append_ok shapeResolvedNodeChunk0602_eq,
    mapM_append_ok shapeResolvedNodeChunk0603_eq,
    mapM_append_ok shapeResolvedNodeChunk0604_eq]
  rfl

theorem shapeResolvedCalls06_eq :
    shapeLowered06.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls06 := by snapshot_rfl

theorem shapeByteStep06 : shapeLabels05.2 + itemBytes shapeLowered06.items.reverse = shapeLabels06.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions06_eq
#print axioms shapeResolvedNodes06_eq
end S4Shape.V2
