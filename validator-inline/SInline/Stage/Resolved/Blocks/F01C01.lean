import SInline.Stage.Resolved.Blocks.F01C00

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk0101 : List Encode.Item := lexerLowered01.items.reverse.drop 1024 |>.take 1024
def lexerNodeChunk0101 : List SymbolicNode := lexerLowered01.nodes.reverse.drop 256 |>.take 256
def lexerPC0101 : Nat := lexerLabels00.2 + itemBytes (lexerLowered01.items.reverse.take 1024)
def lexerResolvedChunk0101 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0101 lexerPC0101)
def lexerResolvedNodeChunk0101 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0101.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_950

theorem lexerResolvedChunk0101_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0101 lexerPC0101 = .ok lexerResolvedChunk0101 := by snapshot_rfl
theorem lexerResolvedNodeChunk0101_eq : lexerNodeChunk0101.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk0101 := by snapshot_rfl
theorem lexerPCStep0100 : lexerPC0100 + itemBytes lexerItemChunk0100 = lexerPC0101 := by snapshot_rfl

#print axioms lexerResolvedChunk0101_eq
end SInline.Stage
