import S4Homes.Recipe.R1.Resolved.Blocks.F06C03

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk0604 : List Encode.Item := lexerLowered06.items.reverse.drop 4096
def lexerNodeChunk0604 : List SymbolicNode := lexerLowered06.nodes.reverse.drop 1024
def lexerPC0604 : Nat := lexerLabels05.2 + itemBytes (lexerLowered06.items.reverse.take 4096)
def lexerResolvedChunk0604 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0604 lexerPC0604)
def lexerResolvedNodeChunk0604 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0604.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_948

theorem lexerResolvedChunk0604_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0604 lexerPC0604 =
      .ok lexerResolvedChunk0604 := by snapshot_rfl

theorem lexerResolvedNodeChunk0604_eq : lexerNodeChunk0604.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk0604 := by snapshot_rfl

theorem lexerPCStep0603 : lexerPC0603 + itemBytes lexerItemChunk0603 = lexerPC0604 := by
  snapshot_rfl

#print axioms lexerResolvedChunk0604_eq
#print axioms lexerResolvedNodeChunk0604_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
