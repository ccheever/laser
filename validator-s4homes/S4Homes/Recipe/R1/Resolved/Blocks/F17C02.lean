import S4Homes.Recipe.R1.Resolved.Blocks.F17C01

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk1702 : List Encode.Item := lexerLowered17.items.reverse.drop 2048 |>.take 1024
def lexerNodeChunk1702 : List SymbolicNode := lexerLowered17.nodes.reverse.drop 512 |>.take 256
def lexerPC1702 : Nat := lexerLabels16.2 + itemBytes (lexerLowered17.items.reverse.take 2048)
def lexerResolvedChunk1702 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1702 lexerPC1702)
def lexerResolvedNodeChunk1702 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1702.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_934

theorem lexerResolvedChunk1702_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1702 lexerPC1702 =
      .ok lexerResolvedChunk1702 := by snapshot_rfl

theorem lexerResolvedNodeChunk1702_eq : lexerNodeChunk1702.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk1702 := by snapshot_rfl

theorem lexerPCStep1701 : lexerPC1701 + itemBytes lexerItemChunk1701 = lexerPC1702 := by
  snapshot_rfl

#print axioms lexerResolvedChunk1702_eq
#print axioms lexerResolvedNodeChunk1702_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
