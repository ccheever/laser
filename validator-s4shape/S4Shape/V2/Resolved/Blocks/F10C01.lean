import S4Shape.V2.Resolved.Blocks.F10C00

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk1001 : List Encode.Item := shapeLowered10.items.reverse.drop 1024 |>.take 1024
def shapeNodeChunk1001 : List SymbolicNode := shapeLowered10.nodes.reverse.drop 256 |>.take 256
def shapePC1001 : Nat := shapeLabels09.2 + itemBytes (shapeLowered10.items.reverse.take 1024)
def shapeResolvedChunk1001 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1001 shapePC1001)
def shapeResolvedNodeChunk1001 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk1001.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_949

theorem shapeResolvedChunk1001_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1001 shapePC1001 =
      .ok shapeResolvedChunk1001 := by snapshot_rfl

theorem shapeResolvedNodeChunk1001_eq : shapeNodeChunk1001.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk1001 := by snapshot_rfl

theorem shapePCStep1000 : shapePC1000 + itemBytes shapeItemChunk1000 = shapePC1001 := by
  snapshot_rfl

#print axioms shapeResolvedChunk1001_eq
#print axioms shapeResolvedNodeChunk1001_eq
end S4Shape.V2
