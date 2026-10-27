import SInline.Stage.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk0100 : List Encode.Item := lexerLowered01.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk0100 : List SymbolicNode := lexerLowered01.nodes.reverse.drop 0 |>.take 256
def lexerPC0100 : Nat := lexerLabels00.2 + itemBytes (lexerLowered01.items.reverse.take 0)
def lexerResolvedChunk0100 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0100 lexerPC0100)
def lexerResolvedNodeChunk0100 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0100.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_950

theorem lexerResolvedChunk0100_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0100 lexerPC0100 = .ok lexerResolvedChunk0100 := by snapshot_rfl
theorem lexerResolvedNodeChunk0100_eq : lexerNodeChunk0100.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk0100 := by snapshot_rfl

#print axioms lexerResolvedChunk0100_eq
end SInline.Stage
