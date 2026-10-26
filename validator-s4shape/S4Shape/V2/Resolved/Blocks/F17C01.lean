import S4Shape.V2.Resolved.Blocks.F17C00

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk1701 : List Encode.Item := shapeLowered17.items.reverse.drop 1024 |>.take 1024
def shapeNodeChunk1701 : List SymbolicNode := shapeLowered17.nodes.reverse.drop 256 |>.take 256
def shapePC1701 : Nat := shapeLabels16.2 + itemBytes (shapeLowered17.items.reverse.take 1024)
def shapeResolvedChunk1701 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1701 shapePC1701)
def shapeResolvedNodeChunk1701 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk1701.mapM (resolveNode shapeLabels17.1)) from compilationScan

theorem shapeResolvedChunk1701_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1701 shapePC1701 =
      .ok shapeResolvedChunk1701 := by snapshot_rfl

theorem shapeResolvedNodeChunk1701_eq : shapeNodeChunk1701.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk1701 := by snapshot_rfl

theorem shapePCStep1700 : shapePC1700 + itemBytes shapeItemChunk1700 = shapePC1701 := by
  snapshot_rfl

#print axioms shapeResolvedChunk1701_eq
#print axioms shapeResolvedNodeChunk1701_eq
end S4Shape.V2
