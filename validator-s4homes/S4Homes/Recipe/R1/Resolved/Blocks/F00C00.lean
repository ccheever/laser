import S4Homes.Recipe.R1.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk0000 : List Encode.Item := lexerLowered00.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk0000 : List SymbolicNode := lexerLowered00.nodes.reverse.drop 0 |>.take 256
def lexerPC0000 : Nat := 0 + itemBytes (lexerLowered00.items.reverse.take 0)
def lexerResolvedChunk0000 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0000 lexerPC0000)
def lexerResolvedNodeChunk0000 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0000.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_935

theorem lexerResolvedChunk0000_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0000 lexerPC0000 =
      .ok lexerResolvedChunk0000 := by snapshot_rfl

theorem lexerResolvedNodeChunk0000_eq : lexerNodeChunk0000.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk0000 := by snapshot_rfl

#print axioms lexerResolvedChunk0000_eq
#print axioms lexerResolvedNodeChunk0000_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
