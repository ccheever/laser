import S4Homes.Recipe.R1.Resolved.Blocks.F10C02

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk1003 : List Encode.Item := lexerLowered10.items.reverse.drop 3072
def lexerNodeChunk1003 : List SymbolicNode := lexerLowered10.nodes.reverse.drop 768
def lexerPC1003 : Nat := lexerLabels09.2 + itemBytes (lexerLowered10.items.reverse.take 3072)
def lexerResolvedChunk1003 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1003 lexerPC1003)
def lexerResolvedNodeChunk1003 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1003.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_949

theorem lexerResolvedChunk1003_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1003 lexerPC1003 =
      .ok lexerResolvedChunk1003 := by snapshot_rfl

theorem lexerResolvedNodeChunk1003_eq : lexerNodeChunk1003.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk1003 := by snapshot_rfl

theorem lexerPCStep1002 : lexerPC1002 + itemBytes lexerItemChunk1002 = lexerPC1003 := by
  snapshot_rfl

#print axioms lexerResolvedChunk1003_eq
#print axioms lexerResolvedNodeChunk1003_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
