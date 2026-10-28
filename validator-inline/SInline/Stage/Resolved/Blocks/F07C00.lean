import SInline.Stage.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk0700 : List Encode.Item := lexerLowered07.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk0700 : List SymbolicNode := lexerLowered07.nodes.reverse.drop 0 |>.take 256
def lexerPC0700 : Nat := lexerLabels06.2 + itemBytes (lexerLowered07.items.reverse.take 0)
def lexerResolvedChunk0700 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0700 lexerPC0700)
def lexerResolvedNodeChunk0700 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0700.mapM (resolveNode lexerLabels17.1)) from S4Shape.V2.shapeEmit

theorem lexerResolvedChunk0700_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0700 lexerPC0700 = .ok lexerResolvedChunk0700 := by snapshot_rfl
theorem lexerResolvedNodeChunk0700_eq : lexerNodeChunk0700.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk0700 := by snapshot_rfl

#print axioms lexerResolvedChunk0700_eq
end SInline.Stage
