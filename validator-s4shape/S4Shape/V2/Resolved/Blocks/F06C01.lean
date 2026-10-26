import S4Shape.V2.Resolved.Blocks.F06C00

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk0601 : List Encode.Item := shapeLowered06.items.reverse.drop 1024 |>.take 1024
def shapeNodeChunk0601 : List SymbolicNode := shapeLowered06.nodes.reverse.drop 256 |>.take 256
def shapePC0601 : Nat := shapeLabels05.2 + itemBytes (shapeLowered06.items.reverse.take 1024)
def shapeResolvedChunk0601 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0601 shapePC0601)
def shapeResolvedNodeChunk0601 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk0601.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_948

theorem shapeResolvedChunk0601_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0601 shapePC0601 =
      .ok shapeResolvedChunk0601 := by snapshot_rfl

theorem shapeResolvedNodeChunk0601_eq : shapeNodeChunk0601.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk0601 := by snapshot_rfl

theorem shapePCStep0600 : shapePC0600 + itemBytes shapeItemChunk0600 = shapePC0601 := by
  snapshot_rfl

#print axioms shapeResolvedChunk0601_eq
#print axioms shapeResolvedNodeChunk0601_eq
end S4Shape.V2
