import S4Homes.Recipe.R1.Resolved.Blocks.F10C03

-- @ref LLP 0002.003#34-producers — compose bounded resolution checks for this function.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions10 : List Arm64.Instr :=
  lexerResolvedChunk1000 ++ (lexerResolvedChunk1001 ++ (lexerResolvedChunk1002 ++ (lexerResolvedChunk1003 ++ ([]))))
def lexerResolvedNodes10 : List NodeBoundary :=
  lexerResolvedNodeChunk1000 ++ (lexerResolvedNodeChunk1001 ++ (lexerResolvedNodeChunk1002 ++ (lexerResolvedNodeChunk1003 ++ ([]))))
def lexerResolvedCalls10 : List CallBoundary := resolved_calls%
  (lexerLowered10.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_949

theorem lexerItemChunks10 : lexerLowered10.items.reverse =
  lexerItemChunk1000 ++ (lexerItemChunk1001 ++ (lexerItemChunk1002 ++ (lexerItemChunk1003 ++ ([])))) := by snapshot_rfl

theorem lexerNodeChunks10 : lexerLowered10.nodes.reverse =
  lexerNodeChunk1000 ++ (lexerNodeChunk1001 ++ (lexerNodeChunk1002 ++ (lexerNodeChunk1003 ++ ([])))) := by snapshot_rfl

theorem lexerResolvedInstructions10_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered10.items.reverse lexerLabels09.2 =
      .ok lexerResolvedInstructions10 := by
  rewrite [lexerItemChunks10]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC1000 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk1000_eq, lexerPCStep1000,
    resolveItems_append_ok lexerResolvedChunk1001_eq, lexerPCStep1001,
    resolveItems_append_ok lexerResolvedChunk1002_eq, lexerPCStep1002,
    resolveItems_append_ok lexerResolvedChunk1003_eq]
  rfl

theorem lexerResolvedNodes10_eq :
    lexerLowered10.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes10 := by
  rewrite [lexerNodeChunks10]
  rewrite [mapM_append_ok lexerResolvedNodeChunk1000_eq,
    mapM_append_ok lexerResolvedNodeChunk1001_eq,
    mapM_append_ok lexerResolvedNodeChunk1002_eq,
    mapM_append_ok lexerResolvedNodeChunk1003_eq]
  rfl

theorem lexerResolvedCalls10_eq :
    lexerLowered10.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls10 := by snapshot_rfl

theorem lexerByteStep10 : lexerLabels09.2 + itemBytes lexerLowered10.items.reverse = lexerLabels10.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions10_eq
#print axioms lexerResolvedNodes10_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
