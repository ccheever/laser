import S4Homes.Recipe.R1.Resolved.Blocks.F06C04

-- @ref LLP 0002.003#34-producers — compose bounded resolution checks for this function.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions06 : List Arm64.Instr :=
  lexerResolvedChunk0600 ++ (lexerResolvedChunk0601 ++ (lexerResolvedChunk0602 ++ (lexerResolvedChunk0603 ++ (lexerResolvedChunk0604 ++ ([])))))
def lexerResolvedNodes06 : List NodeBoundary :=
  lexerResolvedNodeChunk0600 ++ (lexerResolvedNodeChunk0601 ++ (lexerResolvedNodeChunk0602 ++ (lexerResolvedNodeChunk0603 ++ (lexerResolvedNodeChunk0604 ++ ([])))))
def lexerResolvedCalls06 : List CallBoundary := resolved_calls%
  (lexerLowered06.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_948

theorem lexerItemChunks06 : lexerLowered06.items.reverse =
  lexerItemChunk0600 ++ (lexerItemChunk0601 ++ (lexerItemChunk0602 ++ (lexerItemChunk0603 ++ (lexerItemChunk0604 ++ ([]))))) := by snapshot_rfl

theorem lexerNodeChunks06 : lexerLowered06.nodes.reverse =
  lexerNodeChunk0600 ++ (lexerNodeChunk0601 ++ (lexerNodeChunk0602 ++ (lexerNodeChunk0603 ++ (lexerNodeChunk0604 ++ ([]))))) := by snapshot_rfl

theorem lexerResolvedInstructions06_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered06.items.reverse lexerLabels05.2 =
      .ok lexerResolvedInstructions06 := by
  rewrite [lexerItemChunks06]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC0600 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk0600_eq, lexerPCStep0600,
    resolveItems_append_ok lexerResolvedChunk0601_eq, lexerPCStep0601,
    resolveItems_append_ok lexerResolvedChunk0602_eq, lexerPCStep0602,
    resolveItems_append_ok lexerResolvedChunk0603_eq, lexerPCStep0603,
    resolveItems_append_ok lexerResolvedChunk0604_eq]
  rfl

theorem lexerResolvedNodes06_eq :
    lexerLowered06.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes06 := by
  rewrite [lexerNodeChunks06]
  rewrite [mapM_append_ok lexerResolvedNodeChunk0600_eq,
    mapM_append_ok lexerResolvedNodeChunk0601_eq,
    mapM_append_ok lexerResolvedNodeChunk0602_eq,
    mapM_append_ok lexerResolvedNodeChunk0603_eq,
    mapM_append_ok lexerResolvedNodeChunk0604_eq]
  rfl

theorem lexerResolvedCalls06_eq :
    lexerLowered06.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls06 := by snapshot_rfl

theorem lexerByteStep06 : lexerLabels05.2 + itemBytes lexerLowered06.items.reverse = lexerLabels06.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions06_eq
#print axioms lexerResolvedNodes06_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
