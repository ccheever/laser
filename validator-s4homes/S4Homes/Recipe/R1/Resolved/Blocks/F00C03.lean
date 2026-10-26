import S4Homes.Recipe.R1.Resolved.Blocks.F00C02

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk0003 : List Encode.Item := lexerLowered00.items.reverse.drop 3072 |>.take 1024
def lexerNodeChunk0003 : List SymbolicNode := lexerLowered00.nodes.reverse.drop 768 |>.take 256
def lexerPC0003 : Nat := 0 + itemBytes (lexerLowered00.items.reverse.take 3072)
def lexerResolvedChunk0003 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0003 lexerPC0003)
def lexerResolvedNodeChunk0003 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0003.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_935

theorem lexerResolvedChunk0003_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0003 lexerPC0003 =
      .ok lexerResolvedChunk0003 := by snapshot_rfl

theorem lexerResolvedNodeChunk0003_eq : lexerNodeChunk0003.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk0003 := by snapshot_rfl

theorem lexerPCStep0002 : lexerPC0002 + itemBytes lexerItemChunk0002 = lexerPC0003 := by
  snapshot_rfl

#print axioms lexerResolvedChunk0003_eq
#print axioms lexerResolvedNodeChunk0003_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
