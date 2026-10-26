import S4Homes.Recipe.R1.Resolved.Blocks.F00C05

-- @ref LLP 0002.003#34-producers — compose bounded resolution checks for this function.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions00 : List Arm64.Instr :=
  lexerResolvedChunk0000 ++ (lexerResolvedChunk0001 ++ (lexerResolvedChunk0002 ++ (lexerResolvedChunk0003 ++ (lexerResolvedChunk0004 ++ (lexerResolvedChunk0005 ++ ([]))))))
def lexerResolvedNodes00 : List NodeBoundary :=
  lexerResolvedNodeChunk0000 ++ (lexerResolvedNodeChunk0001 ++ (lexerResolvedNodeChunk0002 ++ (lexerResolvedNodeChunk0003 ++ (lexerResolvedNodeChunk0004 ++ (lexerResolvedNodeChunk0005 ++ ([]))))))
def lexerResolvedCalls00 : List CallBoundary := resolved_calls%
  (lexerLowered00.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_935

theorem lexerItemChunks00 : lexerLowered00.items.reverse =
  lexerItemChunk0000 ++ (lexerItemChunk0001 ++ (lexerItemChunk0002 ++ (lexerItemChunk0003 ++ (lexerItemChunk0004 ++ (lexerItemChunk0005 ++ ([])))))) := by snapshot_rfl

theorem lexerNodeChunks00 : lexerLowered00.nodes.reverse =
  lexerNodeChunk0000 ++ (lexerNodeChunk0001 ++ (lexerNodeChunk0002 ++ (lexerNodeChunk0003 ++ (lexerNodeChunk0004 ++ (lexerNodeChunk0005 ++ ([])))))) := by snapshot_rfl

theorem lexerResolvedInstructions00_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered00.items.reverse 0 =
      .ok lexerResolvedInstructions00 := by
  rewrite [lexerItemChunks00]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC0000 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk0000_eq, lexerPCStep0000,
    resolveItems_append_ok lexerResolvedChunk0001_eq, lexerPCStep0001,
    resolveItems_append_ok lexerResolvedChunk0002_eq, lexerPCStep0002,
    resolveItems_append_ok lexerResolvedChunk0003_eq, lexerPCStep0003,
    resolveItems_append_ok lexerResolvedChunk0004_eq, lexerPCStep0004,
    resolveItems_append_ok lexerResolvedChunk0005_eq]
  rfl

theorem lexerResolvedNodes00_eq :
    lexerLowered00.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes00 := by
  rewrite [lexerNodeChunks00]
  rewrite [mapM_append_ok lexerResolvedNodeChunk0000_eq,
    mapM_append_ok lexerResolvedNodeChunk0001_eq,
    mapM_append_ok lexerResolvedNodeChunk0002_eq,
    mapM_append_ok lexerResolvedNodeChunk0003_eq,
    mapM_append_ok lexerResolvedNodeChunk0004_eq,
    mapM_append_ok lexerResolvedNodeChunk0005_eq]
  rfl

theorem lexerResolvedCalls00_eq :
    lexerLowered00.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls00 := by snapshot_rfl

theorem lexerByteStep00 : 0 + itemBytes lexerLowered00.items.reverse = lexerLabels00.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions00_eq
#print axioms lexerResolvedNodes00_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
