import S4Homes.Recipe.R1.Resolved.Blocks.F10C01

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk1002 : List Encode.Item := lexerLowered10.items.reverse.drop 2048 |>.take 1024
def lexerNodeChunk1002 : List SymbolicNode := lexerLowered10.nodes.reverse.drop 512 |>.take 256
def lexerPC1002 : Nat := lexerLabels09.2 + itemBytes (lexerLowered10.items.reverse.take 2048)
def lexerResolvedChunk1002 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1002 lexerPC1002)
def lexerResolvedNodeChunk1002 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1002.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_949

theorem lexerResolvedChunk1002_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1002 lexerPC1002 =
      .ok lexerResolvedChunk1002 := by snapshot_rfl

theorem lexerResolvedNodeChunk1002_eq : lexerNodeChunk1002.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk1002 := by snapshot_rfl

theorem lexerPCStep1001 : lexerPC1001 + itemBytes lexerItemChunk1001 = lexerPC1002 := by
  snapshot_rfl

#print axioms lexerResolvedChunk1002_eq
#print axioms lexerResolvedNodeChunk1002_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
