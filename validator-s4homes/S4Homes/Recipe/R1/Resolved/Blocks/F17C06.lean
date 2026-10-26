import S4Homes.Recipe.R1.Resolved.Blocks.F17C05

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk1706 : List Encode.Item := lexerLowered17.items.reverse.drop 6144 |>.take 1024
def lexerNodeChunk1706 : List SymbolicNode := lexerLowered17.nodes.reverse.drop 1536 |>.take 256
def lexerPC1706 : Nat := lexerLabels16.2 + itemBytes (lexerLowered17.items.reverse.take 6144)
def lexerResolvedChunk1706 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1706 lexerPC1706)
def lexerResolvedNodeChunk1706 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1706.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_934

theorem lexerResolvedChunk1706_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1706 lexerPC1706 =
      .ok lexerResolvedChunk1706 := by snapshot_rfl

theorem lexerResolvedNodeChunk1706_eq : lexerNodeChunk1706.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk1706 := by snapshot_rfl

theorem lexerPCStep1705 : lexerPC1705 + itemBytes lexerItemChunk1705 = lexerPC1706 := by
  snapshot_rfl

#print axioms lexerResolvedChunk1706_eq
#print axioms lexerResolvedNodeChunk1706_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
