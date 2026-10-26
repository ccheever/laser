import S4Homes.Recipe.R1.Resolved.Blocks.F00C01

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk0002 : List Encode.Item := lexerLowered00.items.reverse.drop 2048 |>.take 1024
def lexerNodeChunk0002 : List SymbolicNode := lexerLowered00.nodes.reverse.drop 512 |>.take 256
def lexerPC0002 : Nat := 0 + itemBytes (lexerLowered00.items.reverse.take 2048)
def lexerResolvedChunk0002 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0002 lexerPC0002)
def lexerResolvedNodeChunk0002 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0002.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_935

theorem lexerResolvedChunk0002_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0002 lexerPC0002 =
      .ok lexerResolvedChunk0002 := by snapshot_rfl

theorem lexerResolvedNodeChunk0002_eq : lexerNodeChunk0002.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk0002 := by snapshot_rfl

theorem lexerPCStep0001 : lexerPC0001 + itemBytes lexerItemChunk0001 = lexerPC0002 := by
  snapshot_rfl

#print axioms lexerResolvedChunk0002_eq
#print axioms lexerResolvedNodeChunk0002_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
