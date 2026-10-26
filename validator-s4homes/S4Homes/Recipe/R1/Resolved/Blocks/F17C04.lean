import S4Homes.Recipe.R1.Resolved.Blocks.F17C03

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk1704 : List Encode.Item := lexerLowered17.items.reverse.drop 4096 |>.take 1024
def lexerNodeChunk1704 : List SymbolicNode := lexerLowered17.nodes.reverse.drop 1024 |>.take 256
def lexerPC1704 : Nat := lexerLabels16.2 + itemBytes (lexerLowered17.items.reverse.take 4096)
def lexerResolvedChunk1704 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1704 lexerPC1704)
def lexerResolvedNodeChunk1704 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1704.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_934

theorem lexerResolvedChunk1704_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1704 lexerPC1704 =
      .ok lexerResolvedChunk1704 := by snapshot_rfl

theorem lexerResolvedNodeChunk1704_eq : lexerNodeChunk1704.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk1704 := by snapshot_rfl

theorem lexerPCStep1703 : lexerPC1703 + itemBytes lexerItemChunk1703 = lexerPC1704 := by
  snapshot_rfl

#print axioms lexerResolvedChunk1704_eq
#print axioms lexerResolvedNodeChunk1704_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
