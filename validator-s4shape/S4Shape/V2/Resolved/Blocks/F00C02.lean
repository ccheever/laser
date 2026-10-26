import S4Shape.V2.Resolved.Blocks.F00C01

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk0002 : List Encode.Item := shapeLowered00.items.reverse.drop 2048 |>.take 1024
def shapeNodeChunk0002 : List SymbolicNode := shapeLowered00.nodes.reverse.drop 512 |>.take 256
def shapePC0002 : Nat := 0 + itemBytes (shapeLowered00.items.reverse.take 2048)
def shapeResolvedChunk0002 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0002 shapePC0002)
def shapeResolvedNodeChunk0002 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk0002.mapM (resolveNode shapeLabels17.1)) from compilationRoot

theorem shapeResolvedChunk0002_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0002 shapePC0002 =
      .ok shapeResolvedChunk0002 := by snapshot_rfl

theorem shapeResolvedNodeChunk0002_eq : shapeNodeChunk0002.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk0002 := by snapshot_rfl

theorem shapePCStep0001 : shapePC0001 + itemBytes shapeItemChunk0001 = shapePC0002 := by
  snapshot_rfl

#print axioms shapeResolvedChunk0002_eq
#print axioms shapeResolvedNodeChunk0002_eq
end S4Shape.V2
