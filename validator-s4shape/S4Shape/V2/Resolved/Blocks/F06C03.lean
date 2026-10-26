import S4Shape.V2.Resolved.Blocks.F06C02

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk0603 : List Encode.Item := shapeLowered06.items.reverse.drop 3072 |>.take 1024
def shapeNodeChunk0603 : List SymbolicNode := shapeLowered06.nodes.reverse.drop 768 |>.take 256
def shapePC0603 : Nat := shapeLabels05.2 + itemBytes (shapeLowered06.items.reverse.take 3072)
def shapeResolvedChunk0603 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0603 shapePC0603)
def shapeResolvedNodeChunk0603 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk0603.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_948

theorem shapeResolvedChunk0603_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0603 shapePC0603 =
      .ok shapeResolvedChunk0603 := by snapshot_rfl

theorem shapeResolvedNodeChunk0603_eq : shapeNodeChunk0603.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk0603 := by snapshot_rfl

theorem shapePCStep0602 : shapePC0602 + itemBytes shapeItemChunk0602 = shapePC0603 := by
  snapshot_rfl

#print axioms shapeResolvedChunk0603_eq
#print axioms shapeResolvedNodeChunk0603_eq
end S4Shape.V2
