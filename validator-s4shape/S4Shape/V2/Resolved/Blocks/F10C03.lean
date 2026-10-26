import S4Shape.V2.Resolved.Blocks.F10C02

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk1003 : List Encode.Item := shapeLowered10.items.reverse.drop 3072
def shapeNodeChunk1003 : List SymbolicNode := shapeLowered10.nodes.reverse.drop 768
def shapePC1003 : Nat := shapeLabels09.2 + itemBytes (shapeLowered10.items.reverse.take 3072)
def shapeResolvedChunk1003 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1003 shapePC1003)
def shapeResolvedNodeChunk1003 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk1003.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_949

theorem shapeResolvedChunk1003_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1003 shapePC1003 =
      .ok shapeResolvedChunk1003 := by snapshot_rfl

theorem shapeResolvedNodeChunk1003_eq : shapeNodeChunk1003.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk1003 := by snapshot_rfl

theorem shapePCStep1002 : shapePC1002 + itemBytes shapeItemChunk1002 = shapePC1003 := by
  snapshot_rfl

#print axioms shapeResolvedChunk1003_eq
#print axioms shapeResolvedNodeChunk1003_eq
end S4Shape.V2
