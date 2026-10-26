import S4Homes.Recipe.R1.Resolved.Blocks.F10C00

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk1001 : List Encode.Item := lexerLowered10.items.reverse.drop 1024 |>.take 1024
def lexerNodeChunk1001 : List SymbolicNode := lexerLowered10.nodes.reverse.drop 256 |>.take 256
def lexerPC1001 : Nat := lexerLabels09.2 + itemBytes (lexerLowered10.items.reverse.take 1024)
def lexerResolvedChunk1001 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1001 lexerPC1001)
def lexerResolvedNodeChunk1001 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1001.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_949

theorem lexerResolvedChunk1001_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1001 lexerPC1001 =
      .ok lexerResolvedChunk1001 := by snapshot_rfl

theorem lexerResolvedNodeChunk1001_eq : lexerNodeChunk1001.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk1001 := by snapshot_rfl

theorem lexerPCStep1000 : lexerPC1000 + itemBytes lexerItemChunk1000 = lexerPC1001 := by
  snapshot_rfl

#print axioms lexerResolvedChunk1001_eq
#print axioms lexerResolvedNodeChunk1001_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
