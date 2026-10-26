import S4Shape.V2.Resolved.Blocks.F10C01

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk1002 : List Encode.Item := shapeLowered10.items.reverse.drop 2048 |>.take 1024
def shapeNodeChunk1002 : List SymbolicNode := shapeLowered10.nodes.reverse.drop 512 |>.take 256
def shapePC1002 : Nat := shapeLabels09.2 + itemBytes (shapeLowered10.items.reverse.take 2048)
def shapeResolvedChunk1002 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1002 shapePC1002)
def shapeResolvedNodeChunk1002 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk1002.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_949

theorem shapeResolvedChunk1002_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1002 shapePC1002 =
      .ok shapeResolvedChunk1002 := by snapshot_rfl

theorem shapeResolvedNodeChunk1002_eq : shapeNodeChunk1002.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk1002 := by snapshot_rfl

theorem shapePCStep1001 : shapePC1001 + itemBytes shapeItemChunk1001 = shapePC1002 := by
  snapshot_rfl

#print axioms shapeResolvedChunk1002_eq
#print axioms shapeResolvedNodeChunk1002_eq
end S4Shape.V2
