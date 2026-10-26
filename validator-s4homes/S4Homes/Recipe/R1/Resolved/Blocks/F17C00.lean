import S4Homes.Recipe.R1.Resolved.F16

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk1700 : List Encode.Item := lexerLowered17.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk1700 : List SymbolicNode := lexerLowered17.nodes.reverse.drop 0 |>.take 256
def lexerPC1700 : Nat := lexerLabels16.2 + itemBytes (lexerLowered17.items.reverse.take 0)
def lexerResolvedChunk1700 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1700 lexerPC1700)
def lexerResolvedNodeChunk1700 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1700.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_934

theorem lexerResolvedChunk1700_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1700 lexerPC1700 =
      .ok lexerResolvedChunk1700 := by snapshot_rfl

theorem lexerResolvedNodeChunk1700_eq : lexerNodeChunk1700.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk1700 := by snapshot_rfl

#print axioms lexerResolvedChunk1700_eq
#print axioms lexerResolvedNodeChunk1700_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
