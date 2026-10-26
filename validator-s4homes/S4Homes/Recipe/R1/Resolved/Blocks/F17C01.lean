import S4Homes.Recipe.R1.Resolved.Blocks.F17C00

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk1701 : List Encode.Item := lexerLowered17.items.reverse.drop 1024 |>.take 1024
def lexerNodeChunk1701 : List SymbolicNode := lexerLowered17.nodes.reverse.drop 256 |>.take 256
def lexerPC1701 : Nat := lexerLabels16.2 + itemBytes (lexerLowered17.items.reverse.take 1024)
def lexerResolvedChunk1701 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1701 lexerPC1701)
def lexerResolvedNodeChunk1701 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1701.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_934

theorem lexerResolvedChunk1701_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1701 lexerPC1701 =
      .ok lexerResolvedChunk1701 := by snapshot_rfl

theorem lexerResolvedNodeChunk1701_eq : lexerNodeChunk1701.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk1701 := by snapshot_rfl

theorem lexerPCStep1700 : lexerPC1700 + itemBytes lexerItemChunk1700 = lexerPC1701 := by
  snapshot_rfl

#print axioms lexerResolvedChunk1701_eq
#print axioms lexerResolvedNodeChunk1701_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
