import S4Shape.V2.Resolved.Blocks.F00C03

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk0004 : List Encode.Item := shapeLowered00.items.reverse.drop 4096 |>.take 1024
def shapeNodeChunk0004 : List SymbolicNode := shapeLowered00.nodes.reverse.drop 1024 |>.take 256
def shapePC0004 : Nat := 0 + itemBytes (shapeLowered00.items.reverse.take 4096)
def shapeResolvedChunk0004 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0004 shapePC0004)
def shapeResolvedNodeChunk0004 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk0004.mapM (resolveNode shapeLabels17.1)) from compilationRoot

theorem shapeResolvedChunk0004_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0004 shapePC0004 =
      .ok shapeResolvedChunk0004 := by snapshot_rfl

theorem shapeResolvedNodeChunk0004_eq : shapeNodeChunk0004.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk0004 := by snapshot_rfl

theorem shapePCStep0003 : shapePC0003 + itemBytes shapeItemChunk0003 = shapePC0004 := by
  snapshot_rfl

#print axioms shapeResolvedChunk0004_eq
#print axioms shapeResolvedNodeChunk0004_eq
end S4Shape.V2
