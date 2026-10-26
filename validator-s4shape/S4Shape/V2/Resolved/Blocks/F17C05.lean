import S4Shape.V2.Resolved.Blocks.F17C04

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk1705 : List Encode.Item := shapeLowered17.items.reverse.drop 5120 |>.take 1024
def shapeNodeChunk1705 : List SymbolicNode := shapeLowered17.nodes.reverse.drop 1280 |>.take 256
def shapePC1705 : Nat := shapeLabels16.2 + itemBytes (shapeLowered17.items.reverse.take 5120)
def shapeResolvedChunk1705 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1705 shapePC1705)
def shapeResolvedNodeChunk1705 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk1705.mapM (resolveNode shapeLabels17.1)) from compilationScan

theorem shapeResolvedChunk1705_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1705 shapePC1705 =
      .ok shapeResolvedChunk1705 := by snapshot_rfl

theorem shapeResolvedNodeChunk1705_eq : shapeNodeChunk1705.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk1705 := by snapshot_rfl

theorem shapePCStep1704 : shapePC1704 + itemBytes shapeItemChunk1704 = shapePC1705 := by
  snapshot_rfl

#print axioms shapeResolvedChunk1705_eq
#print axioms shapeResolvedNodeChunk1705_eq
end S4Shape.V2
