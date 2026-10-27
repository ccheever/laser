import SInline.Stage.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk0200 : List Encode.Item := lexerLowered02.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk0200 : List SymbolicNode := lexerLowered02.nodes.reverse.drop 0 |>.take 256
def lexerPC0200 : Nat := lexerLabels01.2 + itemBytes (lexerLowered02.items.reverse.take 0)
def lexerResolvedChunk0200 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0200 lexerPC0200)
def lexerResolvedNodeChunk0200 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0200.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_942

theorem lexerResolvedChunk0200_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0200 lexerPC0200 = .ok lexerResolvedChunk0200 := by snapshot_rfl
theorem lexerResolvedNodeChunk0200_eq : lexerNodeChunk0200.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk0200 := by snapshot_rfl

#print axioms lexerResolvedChunk0200_eq
end SInline.Stage
