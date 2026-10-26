import S4Shape.V2.Resolved.Blocks.F06C01

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk0602 : List Encode.Item := shapeLowered06.items.reverse.drop 2048 |>.take 1024
def shapeNodeChunk0602 : List SymbolicNode := shapeLowered06.nodes.reverse.drop 512 |>.take 256
def shapePC0602 : Nat := shapeLabels05.2 + itemBytes (shapeLowered06.items.reverse.take 2048)
def shapeResolvedChunk0602 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0602 shapePC0602)
def shapeResolvedNodeChunk0602 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk0602.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_948

theorem shapeResolvedChunk0602_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0602 shapePC0602 =
      .ok shapeResolvedChunk0602 := by snapshot_rfl

theorem shapeResolvedNodeChunk0602_eq : shapeNodeChunk0602.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk0602 := by snapshot_rfl

theorem shapePCStep0601 : shapePC0601 + itemBytes shapeItemChunk0601 = shapePC0602 := by
  snapshot_rfl

#print axioms shapeResolvedChunk0602_eq
#print axioms shapeResolvedNodeChunk0602_eq
end S4Shape.V2
