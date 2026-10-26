import S4Shape.V2.Resolved.Blocks.F06C03

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk0604 : List Encode.Item := shapeLowered06.items.reverse.drop 4096
def shapeNodeChunk0604 : List SymbolicNode := shapeLowered06.nodes.reverse.drop 1024
def shapePC0604 : Nat := shapeLabels05.2 + itemBytes (shapeLowered06.items.reverse.take 4096)
def shapeResolvedChunk0604 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0604 shapePC0604)
def shapeResolvedNodeChunk0604 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk0604.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_948

theorem shapeResolvedChunk0604_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0604 shapePC0604 =
      .ok shapeResolvedChunk0604 := by snapshot_rfl

theorem shapeResolvedNodeChunk0604_eq : shapeNodeChunk0604.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk0604 := by snapshot_rfl

theorem shapePCStep0603 : shapePC0603 + itemBytes shapeItemChunk0603 = shapePC0604 := by
  snapshot_rfl

#print axioms shapeResolvedChunk0604_eq
#print axioms shapeResolvedNodeChunk0604_eq
end S4Shape.V2
