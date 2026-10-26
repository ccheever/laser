import S4Shape.V2.Resolved.Blocks.F10C03

-- @ref LLP 0002.003#34-producers — compose bounded resolution checks for this function.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedInstructions10 : List Arm64.Instr :=
  shapeResolvedChunk1000 ++ (shapeResolvedChunk1001 ++ (shapeResolvedChunk1002 ++ (shapeResolvedChunk1003 ++ ([]))))
def shapeResolvedNodes10 : List NodeBoundary :=
  shapeResolvedNodeChunk1000 ++ (shapeResolvedNodeChunk1001 ++ (shapeResolvedNodeChunk1002 ++ (shapeResolvedNodeChunk1003 ++ ([]))))
def shapeResolvedCalls10 : List CallBoundary := resolved_calls%
  (shapeLowered10.calls.reverse.mapM (resolveCall shapeLabels17.1)) from LaserFragment.fn_949

theorem shapeItemChunks10 : shapeLowered10.items.reverse =
  shapeItemChunk1000 ++ (shapeItemChunk1001 ++ (shapeItemChunk1002 ++ (shapeItemChunk1003 ++ ([])))) := by snapshot_rfl

theorem shapeNodeChunks10 : shapeLowered10.nodes.reverse =
  shapeNodeChunk1000 ++ (shapeNodeChunk1001 ++ (shapeNodeChunk1002 ++ (shapeNodeChunk1003 ++ ([])))) := by snapshot_rfl

theorem shapeResolvedInstructions10_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeLowered10.items.reverse shapeLabels09.2 =
      .ok shapeResolvedInstructions10 := by
  rewrite [shapeItemChunks10]
  change resolveItems shapeLabels17.1 shapeAllLabels.1 _ shapePC1000 = _
  rewrite [resolveItems_append_ok shapeResolvedChunk1000_eq, shapePCStep1000,
    resolveItems_append_ok shapeResolvedChunk1001_eq, shapePCStep1001,
    resolveItems_append_ok shapeResolvedChunk1002_eq, shapePCStep1002,
    resolveItems_append_ok shapeResolvedChunk1003_eq]
  rfl

theorem shapeResolvedNodes10_eq :
    shapeLowered10.nodes.reverse.mapM (resolveNode shapeLabels17.1) =
      .ok shapeResolvedNodes10 := by
  rewrite [shapeNodeChunks10]
  rewrite [mapM_append_ok shapeResolvedNodeChunk1000_eq,
    mapM_append_ok shapeResolvedNodeChunk1001_eq,
    mapM_append_ok shapeResolvedNodeChunk1002_eq,
    mapM_append_ok shapeResolvedNodeChunk1003_eq]
  rfl

theorem shapeResolvedCalls10_eq :
    shapeLowered10.calls.reverse.mapM (resolveCall shapeLabels17.1) =
      .ok shapeResolvedCalls10 := by snapshot_rfl

theorem shapeByteStep10 : shapeLabels09.2 + itemBytes shapeLowered10.items.reverse = shapeLabels10.2 := by
  snapshot_rfl

#print axioms shapeResolvedInstructions10_eq
#print axioms shapeResolvedNodes10_eq
end S4Shape.V2
