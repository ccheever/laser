import S4Shape.V2.Resolved.F09

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk1000 : List Encode.Item := shapeLowered10.items.reverse.drop 0 |>.take 1024
def shapeNodeChunk1000 : List SymbolicNode := shapeLowered10.nodes.reverse.drop 0 |>.take 256
def shapePC1000 : Nat := shapeLabels09.2 + itemBytes (shapeLowered10.items.reverse.take 0)
def shapeResolvedChunk1000 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1000 shapePC1000)
def shapeResolvedNodeChunk1000 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk1000.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_949

theorem shapeResolvedChunk1000_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk1000 shapePC1000 =
      .ok shapeResolvedChunk1000 := by snapshot_rfl

theorem shapeResolvedNodeChunk1000_eq : shapeNodeChunk1000.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk1000 := by snapshot_rfl

#print axioms shapeResolvedChunk1000_eq
#print axioms shapeResolvedNodeChunk1000_eq
end S4Shape.V2
