import S4Shape.V2.Resolved.Blocks.F17C02

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk1703 : List Encode.Item := shapeLowered17.items.reverse.drop 3072 |>.take 1024
def shapeNodeChunk1703 : List SymbolicNode := shapeLowered17.nodes.reverse.drop 768 |>.take 256
def shapePC1703 : Nat := shapeLabels16.2 + itemBytes (shapeLowered17.items.reverse.take 3072)
def shapeResolvedChunk1703 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1703 shapePC1703)
def shapeResolvedNodeChunk1703 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk1703.mapM (resolveNode shapeLabels17.1)) from compilationScan

theorem shapeResolvedChunk1703_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1703 shapePC1703 =
      .ok shapeResolvedChunk1703 := by snapshot_rfl

theorem shapeResolvedNodeChunk1703_eq : shapeNodeChunk1703.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk1703 := by snapshot_rfl

theorem shapePCStep1702 : shapePC1702 + itemBytes shapeItemChunk1702 = shapePC1703 := by
  snapshot_rfl

#print axioms shapeResolvedChunk1703_eq
#print axioms shapeResolvedNodeChunk1703_eq
end S4Shape.V2
