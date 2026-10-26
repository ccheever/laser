import S4Homes.Recipe.R1.Resolved.Blocks.F06C02

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk0603 : List Encode.Item := lexerLowered06.items.reverse.drop 3072 |>.take 1024
def lexerNodeChunk0603 : List SymbolicNode := lexerLowered06.nodes.reverse.drop 768 |>.take 256
def lexerPC0603 : Nat := lexerLabels05.2 + itemBytes (lexerLowered06.items.reverse.take 3072)
def lexerResolvedChunk0603 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0603 lexerPC0603)
def lexerResolvedNodeChunk0603 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0603.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_948

theorem lexerResolvedChunk0603_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0603 lexerPC0603 =
      .ok lexerResolvedChunk0603 := by snapshot_rfl

theorem lexerResolvedNodeChunk0603_eq : lexerNodeChunk0603.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk0603 := by snapshot_rfl

theorem lexerPCStep0602 : lexerPC0602 + itemBytes lexerItemChunk0602 = lexerPC0603 := by
  snapshot_rfl

#print axioms lexerResolvedChunk0603_eq
#print axioms lexerResolvedNodeChunk0603_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
