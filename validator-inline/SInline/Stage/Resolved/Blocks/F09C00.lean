import SInline.Stage.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk0900 : List Encode.Item := lexerLowered09.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk0900 : List SymbolicNode := lexerLowered09.nodes.reverse.drop 0 |>.take 256
def lexerPC0900 : Nat := lexerLabels08.2 + itemBytes (lexerLowered09.items.reverse.take 0)
def lexerResolvedChunk0900 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0900 lexerPC0900)
def lexerResolvedNodeChunk0900 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0900.mapM (resolveNode lexerLabels17.1)) from S4Shape.V2.shapeIdent

theorem lexerResolvedChunk0900_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0900 lexerPC0900 = .ok lexerResolvedChunk0900 := by snapshot_rfl
theorem lexerResolvedNodeChunk0900_eq : lexerNodeChunk0900.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk0900 := by snapshot_rfl

#print axioms lexerResolvedChunk0900_eq
end SInline.Stage
