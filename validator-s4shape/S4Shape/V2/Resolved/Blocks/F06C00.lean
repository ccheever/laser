import S4Shape.V2.Resolved.F05

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk0600 : List Encode.Item := shapeLowered06.items.reverse.drop 0 |>.take 1024
def shapeNodeChunk0600 : List SymbolicNode := shapeLowered06.nodes.reverse.drop 0 |>.take 256
def shapePC0600 : Nat := shapeLabels05.2 + itemBytes (shapeLowered06.items.reverse.take 0)
def shapeResolvedChunk0600 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0600 shapePC0600)
def shapeResolvedNodeChunk0600 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk0600.mapM (resolveNode shapeLabels17.1)) from LaserFragment.fn_948

theorem shapeResolvedChunk0600_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0600 shapePC0600 =
      .ok shapeResolvedChunk0600 := by snapshot_rfl

theorem shapeResolvedNodeChunk0600_eq : shapeNodeChunk0600.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk0600 := by snapshot_rfl

#print axioms shapeResolvedChunk0600_eq
#print axioms shapeResolvedNodeChunk0600_eq
end S4Shape.V2
