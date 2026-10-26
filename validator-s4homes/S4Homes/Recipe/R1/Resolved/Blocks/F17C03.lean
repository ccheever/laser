import S4Homes.Recipe.R1.Resolved.Blocks.F17C02

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk1703 : List Encode.Item := lexerLowered17.items.reverse.drop 3072 |>.take 1024
def lexerNodeChunk1703 : List SymbolicNode := lexerLowered17.nodes.reverse.drop 768 |>.take 256
def lexerPC1703 : Nat := lexerLabels16.2 + itemBytes (lexerLowered17.items.reverse.take 3072)
def lexerResolvedChunk1703 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1703 lexerPC1703)
def lexerResolvedNodeChunk1703 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1703.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_934

theorem lexerResolvedChunk1703_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1703 lexerPC1703 =
      .ok lexerResolvedChunk1703 := by snapshot_rfl

theorem lexerResolvedNodeChunk1703_eq : lexerNodeChunk1703.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk1703 := by snapshot_rfl

theorem lexerPCStep1702 : lexerPC1702 + itemBytes lexerItemChunk1702 = lexerPC1703 := by
  snapshot_rfl

#print axioms lexerResolvedChunk1703_eq
#print axioms lexerResolvedNodeChunk1703_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
