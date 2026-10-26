import S4Shape.V2.Resolved.Blocks.F00C04

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk0005 : List Encode.Item := shapeLowered00.items.reverse.drop 5120
def shapeNodeChunk0005 : List SymbolicNode := shapeLowered00.nodes.reverse.drop 1280
def shapePC0005 : Nat := 0 + itemBytes (shapeLowered00.items.reverse.take 5120)
def shapeResolvedChunk0005 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0005 shapePC0005)
def shapeResolvedNodeChunk0005 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk0005.mapM (resolveNode shapeLabels17.1)) from compilationRoot

theorem shapeResolvedChunk0005_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0005 shapePC0005 =
      .ok shapeResolvedChunk0005 := by snapshot_rfl

theorem shapeResolvedNodeChunk0005_eq : shapeNodeChunk0005.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk0005 := by snapshot_rfl

theorem shapePCStep0004 : shapePC0004 + itemBytes shapeItemChunk0004 = shapePC0005 := by
  snapshot_rfl

#print axioms shapeResolvedChunk0005_eq
#print axioms shapeResolvedNodeChunk0005_eq
end S4Shape.V2
