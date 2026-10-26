import S4Homes.Recipe.R1.Resolved.Blocks.F06C00

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk0601 : List Encode.Item := lexerLowered06.items.reverse.drop 1024 |>.take 1024
def lexerNodeChunk0601 : List SymbolicNode := lexerLowered06.nodes.reverse.drop 256 |>.take 256
def lexerPC0601 : Nat := lexerLabels05.2 + itemBytes (lexerLowered06.items.reverse.take 1024)
def lexerResolvedChunk0601 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0601 lexerPC0601)
def lexerResolvedNodeChunk0601 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0601.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_948

theorem lexerResolvedChunk0601_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0601 lexerPC0601 =
      .ok lexerResolvedChunk0601 := by snapshot_rfl

theorem lexerResolvedNodeChunk0601_eq : lexerNodeChunk0601.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk0601 := by snapshot_rfl

theorem lexerPCStep0600 : lexerPC0600 + itemBytes lexerItemChunk0600 = lexerPC0601 := by
  snapshot_rfl

#print axioms lexerResolvedChunk0601_eq
#print axioms lexerResolvedNodeChunk0601_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
