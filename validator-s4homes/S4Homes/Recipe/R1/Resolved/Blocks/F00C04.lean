import S4Homes.Recipe.R1.Resolved.Blocks.F00C03

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk0004 : List Encode.Item := lexerLowered00.items.reverse.drop 4096 |>.take 1024
def lexerNodeChunk0004 : List SymbolicNode := lexerLowered00.nodes.reverse.drop 1024 |>.take 256
def lexerPC0004 : Nat := 0 + itemBytes (lexerLowered00.items.reverse.take 4096)
def lexerResolvedChunk0004 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0004 lexerPC0004)
def lexerResolvedNodeChunk0004 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0004.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_935

theorem lexerResolvedChunk0004_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0004 lexerPC0004 =
      .ok lexerResolvedChunk0004 := by snapshot_rfl

theorem lexerResolvedNodeChunk0004_eq : lexerNodeChunk0004.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk0004 := by snapshot_rfl

theorem lexerPCStep0003 : lexerPC0003 + itemBytes lexerItemChunk0003 = lexerPC0004 := by
  snapshot_rfl

#print axioms lexerResolvedChunk0004_eq
#print axioms lexerResolvedNodeChunk0004_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
