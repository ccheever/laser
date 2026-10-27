import SInline.Stage.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk0500 : List Encode.Item := lexerLowered05.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk0500 : List SymbolicNode := lexerLowered05.nodes.reverse.drop 0 |>.take 256
def lexerPC0500 : Nat := lexerLabels04.2 + itemBytes (lexerLowered05.items.reverse.take 0)
def lexerResolvedChunk0500 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0500 lexerPC0500)
def lexerResolvedNodeChunk0500 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0500.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_940

theorem lexerResolvedChunk0500_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0500 lexerPC0500 = .ok lexerResolvedChunk0500 := by snapshot_rfl
theorem lexerResolvedNodeChunk0500_eq : lexerNodeChunk0500.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk0500 := by snapshot_rfl

#print axioms lexerResolvedChunk0500_eq
end SInline.Stage
