import S4Homes.Recipe.R1.Resolved.F09

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk1000 : List Encode.Item := lexerLowered10.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk1000 : List SymbolicNode := lexerLowered10.nodes.reverse.drop 0 |>.take 256
def lexerPC1000 : Nat := lexerLabels09.2 + itemBytes (lexerLowered10.items.reverse.take 0)
def lexerResolvedChunk1000 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1000 lexerPC1000)
def lexerResolvedNodeChunk1000 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1000.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_949

theorem lexerResolvedChunk1000_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1000 lexerPC1000 =
      .ok lexerResolvedChunk1000 := by snapshot_rfl

theorem lexerResolvedNodeChunk1000_eq : lexerNodeChunk1000.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk1000 := by snapshot_rfl

#print axioms lexerResolvedChunk1000_eq
#print axioms lexerResolvedNodeChunk1000_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
