import S4Shape.V2.Resolved.Blocks.F17C06

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk1707 : List Encode.Item := shapeLowered17.items.reverse.drop 7168
def shapeNodeChunk1707 : List SymbolicNode := shapeLowered17.nodes.reverse.drop 1792
def shapePC1707 : Nat := shapeLabels16.2 + itemBytes (shapeLowered17.items.reverse.take 7168)
def shapeResolvedChunk1707 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1707 shapePC1707)
def shapeResolvedNodeChunk1707 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk1707.mapM (resolveNode shapeLabels17.1)) from compilationScan

theorem shapeResolvedChunk1707_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1707 shapePC1707 =
      .ok shapeResolvedChunk1707 := by snapshot_rfl

theorem shapeResolvedNodeChunk1707_eq : shapeNodeChunk1707.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk1707 := by snapshot_rfl

theorem shapePCStep1706 : shapePC1706 + itemBytes shapeItemChunk1706 = shapePC1707 := by
  snapshot_rfl

#print axioms shapeResolvedChunk1707_eq
#print axioms shapeResolvedNodeChunk1707_eq
end S4Shape.V2
