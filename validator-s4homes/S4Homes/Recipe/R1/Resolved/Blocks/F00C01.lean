import S4Homes.Recipe.R1.Resolved.Blocks.F00C00

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk0001 : List Encode.Item := lexerLowered00.items.reverse.drop 1024 |>.take 1024
def lexerNodeChunk0001 : List SymbolicNode := lexerLowered00.nodes.reverse.drop 256 |>.take 256
def lexerPC0001 : Nat := 0 + itemBytes (lexerLowered00.items.reverse.take 1024)
def lexerResolvedChunk0001 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0001 lexerPC0001)
def lexerResolvedNodeChunk0001 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0001.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_935

theorem lexerResolvedChunk0001_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0001 lexerPC0001 =
      .ok lexerResolvedChunk0001 := by snapshot_rfl

theorem lexerResolvedNodeChunk0001_eq : lexerNodeChunk0001.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk0001 := by snapshot_rfl

theorem lexerPCStep0000 : lexerPC0000 + itemBytes lexerItemChunk0000 = lexerPC0001 := by
  snapshot_rfl

#print axioms lexerResolvedChunk0001_eq
#print axioms lexerResolvedNodeChunk0001_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
