import S4Shape.V2.Resolved.Blocks.F17C01

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk1702 : List Encode.Item := shapeLowered17.items.reverse.drop 2048 |>.take 1024
def shapeNodeChunk1702 : List SymbolicNode := shapeLowered17.nodes.reverse.drop 512 |>.take 256
def shapePC1702 : Nat := shapeLabels16.2 + itemBytes (shapeLowered17.items.reverse.take 2048)
def shapeResolvedChunk1702 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1702 shapePC1702)
def shapeResolvedNodeChunk1702 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk1702.mapM (resolveNode shapeLabels17.1)) from compilationScan

theorem shapeResolvedChunk1702_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1702 shapePC1702 =
      .ok shapeResolvedChunk1702 := by snapshot_rfl

theorem shapeResolvedNodeChunk1702_eq : shapeNodeChunk1702.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk1702 := by snapshot_rfl

theorem shapePCStep1701 : shapePC1701 + itemBytes shapeItemChunk1701 = shapePC1702 := by
  snapshot_rfl

#print axioms shapeResolvedChunk1702_eq
#print axioms shapeResolvedNodeChunk1702_eq
end S4Shape.V2
