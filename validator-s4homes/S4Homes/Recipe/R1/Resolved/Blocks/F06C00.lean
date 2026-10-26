import S4Homes.Recipe.R1.Resolved.F05

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk0600 : List Encode.Item := lexerLowered06.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk0600 : List SymbolicNode := lexerLowered06.nodes.reverse.drop 0 |>.take 256
def lexerPC0600 : Nat := lexerLabels05.2 + itemBytes (lexerLowered06.items.reverse.take 0)
def lexerResolvedChunk0600 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0600 lexerPC0600)
def lexerResolvedNodeChunk0600 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0600.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_948

theorem lexerResolvedChunk0600_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0600 lexerPC0600 =
      .ok lexerResolvedChunk0600 := by snapshot_rfl

theorem lexerResolvedNodeChunk0600_eq : lexerNodeChunk0600.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk0600 := by snapshot_rfl

#print axioms lexerResolvedChunk0600_eq
#print axioms lexerResolvedNodeChunk0600_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
