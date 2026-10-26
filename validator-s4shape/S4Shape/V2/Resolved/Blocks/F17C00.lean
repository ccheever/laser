import S4Shape.V2.Resolved.F16

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk1700 : List Encode.Item := shapeLowered17.items.reverse.drop 0 |>.take 1024
def shapeNodeChunk1700 : List SymbolicNode := shapeLowered17.nodes.reverse.drop 0 |>.take 256
def shapePC1700 : Nat := shapeLabels16.2 + itemBytes (shapeLowered17.items.reverse.take 0)
def shapeResolvedChunk1700 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1700 shapePC1700)
def shapeResolvedNodeChunk1700 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk1700.mapM (resolveNode shapeLabels17.1)) from compilationScan

theorem shapeResolvedChunk1700_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1700 shapePC1700 =
      .ok shapeResolvedChunk1700 := by snapshot_rfl

theorem shapeResolvedNodeChunk1700_eq : shapeNodeChunk1700.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk1700 := by snapshot_rfl

#print axioms shapeResolvedChunk1700_eq
#print axioms shapeResolvedNodeChunk1700_eq
end S4Shape.V2
