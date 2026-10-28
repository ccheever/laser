import SInline.Stage.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk0400 : List Encode.Item := lexerLowered04.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk0400 : List SymbolicNode := lexerLowered04.nodes.reverse.drop 0 |>.take 256
def lexerPC0400 : Nat := lexerLabels03.2 + itemBytes (lexerLowered04.items.reverse.take 0)
def lexerResolvedChunk0400 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0400 lexerPC0400)
def lexerResolvedNodeChunk0400 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0400.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_939

theorem lexerResolvedChunk0400_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0400 lexerPC0400 = .ok lexerResolvedChunk0400 := by snapshot_rfl
theorem lexerResolvedNodeChunk0400_eq : lexerNodeChunk0400.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk0400 := by snapshot_rfl

#print axioms lexerResolvedChunk0400_eq
end SInline.Stage
