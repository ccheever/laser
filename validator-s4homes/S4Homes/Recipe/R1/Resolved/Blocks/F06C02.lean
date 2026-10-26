import S4Homes.Recipe.R1.Resolved.Blocks.F06C01

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk0602 : List Encode.Item := lexerLowered06.items.reverse.drop 2048 |>.take 1024
def lexerNodeChunk0602 : List SymbolicNode := lexerLowered06.nodes.reverse.drop 512 |>.take 256
def lexerPC0602 : Nat := lexerLabels05.2 + itemBytes (lexerLowered06.items.reverse.take 2048)
def lexerResolvedChunk0602 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0602 lexerPC0602)
def lexerResolvedNodeChunk0602 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0602.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_948

theorem lexerResolvedChunk0602_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0602 lexerPC0602 =
      .ok lexerResolvedChunk0602 := by snapshot_rfl

theorem lexerResolvedNodeChunk0602_eq : lexerNodeChunk0602.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk0602 := by snapshot_rfl

theorem lexerPCStep0601 : lexerPC0601 + itemBytes lexerItemChunk0601 = lexerPC0602 := by
  snapshot_rfl

#print axioms lexerResolvedChunk0602_eq
#print axioms lexerResolvedNodeChunk0602_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
