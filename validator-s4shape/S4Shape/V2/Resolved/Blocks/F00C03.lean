import S4Shape.V2.Resolved.Blocks.F00C02

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk0003 : List Encode.Item := shapeLowered00.items.reverse.drop 3072 |>.take 1024
def shapeNodeChunk0003 : List SymbolicNode := shapeLowered00.nodes.reverse.drop 768 |>.take 256
def shapePC0003 : Nat := 0 + itemBytes (shapeLowered00.items.reverse.take 3072)
def shapeResolvedChunk0003 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0003 shapePC0003)
def shapeResolvedNodeChunk0003 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk0003.mapM (resolveNode shapeLabels17.1)) from compilationRoot

theorem shapeResolvedChunk0003_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0003 shapePC0003 =
      .ok shapeResolvedChunk0003 := by snapshot_rfl

theorem shapeResolvedNodeChunk0003_eq : shapeNodeChunk0003.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk0003 := by snapshot_rfl

theorem shapePCStep0002 : shapePC0002 + itemBytes shapeItemChunk0002 = shapePC0003 := by
  snapshot_rfl

#print axioms shapeResolvedChunk0003_eq
#print axioms shapeResolvedNodeChunk0003_eq
end S4Shape.V2
