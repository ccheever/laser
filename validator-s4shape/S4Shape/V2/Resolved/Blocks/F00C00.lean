import S4Shape.V2.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bound instruction and metadata resolution by blocks.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeItemChunk0000 : List Encode.Item := shapeLowered00.items.reverse.drop 0 |>.take 1024
def shapeNodeChunk0000 : List SymbolicNode := shapeLowered00.nodes.reverse.drop 0 |>.take 256
def shapePC0000 : Nat := 0 + itemBytes (shapeLowered00.items.reverse.take 0)
def shapeResolvedChunk0000 : List Arm64.Instr := resolved_instructions%
  (resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0000 shapePC0000)
def shapeResolvedNodeChunk0000 : List NodeBoundary := resolved_nodes%
  (shapeNodeChunk0000.mapM (resolveNode shapeLabels17.1)) from compilationRoot

theorem shapeResolvedChunk0000_eq :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeItemChunk0000 shapePC0000 =
      .ok shapeResolvedChunk0000 := by snapshot_rfl

theorem shapeResolvedNodeChunk0000_eq : shapeNodeChunk0000.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedNodeChunk0000 := by snapshot_rfl

#print axioms shapeResolvedChunk0000_eq
#print axioms shapeResolvedNodeChunk0000_eq
end S4Shape.V2
