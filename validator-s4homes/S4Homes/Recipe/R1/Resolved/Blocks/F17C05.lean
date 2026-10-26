import S4Homes.Recipe.R1.Resolved.Blocks.F17C04

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk1705 : List Encode.Item := lexerLowered17.items.reverse.drop 5120 |>.take 1024
def lexerNodeChunk1705 : List SymbolicNode := lexerLowered17.nodes.reverse.drop 1280 |>.take 256
def lexerPC1705 : Nat := lexerLabels16.2 + itemBytes (lexerLowered17.items.reverse.take 5120)
def lexerResolvedChunk1705 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1705 lexerPC1705)
def lexerResolvedNodeChunk1705 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1705.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_934

theorem lexerResolvedChunk1705_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1705 lexerPC1705 =
      .ok lexerResolvedChunk1705 := by snapshot_rfl

theorem lexerResolvedNodeChunk1705_eq : lexerNodeChunk1705.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk1705 := by snapshot_rfl

theorem lexerPCStep1704 : lexerPC1704 + itemBytes lexerItemChunk1704 = lexerPC1705 := by
  snapshot_rfl

#print axioms lexerResolvedChunk1705_eq
#print axioms lexerResolvedNodeChunk1705_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
