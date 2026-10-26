import S4Shape.V2.Resolved.Blocks.F17C05

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk1706 : List Encode.Item := shapeLowered17.items.reverse.drop 6144 |>.take 1024
def shapeNodeChunk1706 : List SymbolicNode := shapeLowered17.nodes.reverse.drop 1536 |>.take 256
def shapePC1706 : Nat := shapeLabels16.2 + itemBytes (shapeLowered17.items.reverse.take 6144)
def shapeResolvedChunk1706 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1706 shapePC1706)
def shapeResolvedNodeChunk1706 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk1706.mapM (resolveNode shapeLabels17.1)) from compilationScan

theorem shapeResolvedChunk1706_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1706 shapePC1706 =
      .ok shapeResolvedChunk1706 := by snapshot_rfl

theorem shapeResolvedNodeChunk1706_eq : shapeNodeChunk1706.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk1706 := by snapshot_rfl

theorem shapePCStep1705 : shapePC1705 + itemBytes shapeItemChunk1705 = shapePC1706 := by
  snapshot_rfl

#print axioms shapeResolvedChunk1706_eq
#print axioms shapeResolvedNodeChunk1706_eq
end S4Shape.V2
