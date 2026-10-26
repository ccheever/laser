import S4Shape.V2.Resolved.Blocks.F00C00

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk0001 : List Encode.Item := shapeLowered00.items.reverse.drop 1024 |>.take 1024
def shapeNodeChunk0001 : List SymbolicNode := shapeLowered00.nodes.reverse.drop 256 |>.take 256
def shapePC0001 : Nat := 0 + itemBytes (shapeLowered00.items.reverse.take 1024)
def shapeResolvedChunk0001 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0001 shapePC0001)
def shapeResolvedNodeChunk0001 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk0001.mapM (resolveNode shapeLabels17.1)) from compilationRoot

theorem shapeResolvedChunk0001_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0001 shapePC0001 =
      .ok shapeResolvedChunk0001 := by snapshot_rfl

theorem shapeResolvedNodeChunk0001_eq : shapeNodeChunk0001.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk0001 := by snapshot_rfl

theorem shapePCStep0000 : shapePC0000 + itemBytes shapeItemChunk0000 = shapePC0001 := by
  snapshot_rfl

#print axioms shapeResolvedChunk0001_eq
#print axioms shapeResolvedNodeChunk0001_eq
end S4Shape.V2
