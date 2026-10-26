import S4Shape.V2.Resolved.Blocks.F17C03

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk1704 : List Encode.Item := shapeLowered17.items.reverse.drop 4096 |>.take 1024
def shapeNodeChunk1704 : List SymbolicNode := shapeLowered17.nodes.reverse.drop 1024 |>.take 256
def shapePC1704 : Nat := shapeLabels16.2 + itemBytes (shapeLowered17.items.reverse.take 4096)
def shapeResolvedChunk1704 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1704 shapePC1704)
def shapeResolvedNodeChunk1704 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk1704.mapM (resolveNode shapeLabels17.1)) from compilationScan

theorem shapeResolvedChunk1704_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1704 shapePC1704 =
      .ok shapeResolvedChunk1704 := by snapshot_rfl

theorem shapeResolvedNodeChunk1704_eq : shapeNodeChunk1704.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk1704 := by snapshot_rfl

theorem shapePCStep1703 : shapePC1703 + itemBytes shapeItemChunk1703 = shapePC1704 := by
  snapshot_rfl

#print axioms shapeResolvedChunk1704_eq
#print axioms shapeResolvedNodeChunk1704_eq
end S4Shape.V2
