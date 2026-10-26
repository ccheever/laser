import S4V2R.V2.Stage.Resolved.Blocks.F00C04

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4V2R.V2.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerItemChunk0005 : List Encode.Item := lexerLowered00.items.reverse.drop 5120
def lexerNodeChunk0005 : List SymbolicNode := lexerLowered00.nodes.reverse.drop 1280
def lexerPC0005 : Nat := 0 + itemBytes (lexerLowered00.items.reverse.take 5120)
def lexerResolvedChunk0005 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0005 lexerPC0005)
def lexerResolvedNodeChunk0005 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0005.mapM (resolveNode lexerLabels17.1)) from S4Shape.V2.compilationRoot

theorem lexerResolvedChunk0005_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0005 lexerPC0005 =
      .ok lexerResolvedChunk0005 := by snapshot_rfl

theorem lexerResolvedNodeChunk0005_eq : lexerNodeChunk0005.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedNodeChunk0005 := by snapshot_rfl

theorem lexerPCStep0004 : lexerPC0004 + itemBytes lexerItemChunk0004 = lexerPC0005 := by
  snapshot_rfl

#print axioms lexerResolvedChunk0005_eq
#print axioms lexerResolvedNodeChunk0005_eq
end S4V2R.V2.Stage
