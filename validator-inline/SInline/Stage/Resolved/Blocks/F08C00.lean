import SInline.Stage.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk0800 : List Encode.Item := lexerLowered08.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk0800 : List SymbolicNode := lexerLowered08.nodes.reverse.drop 0 |>.take 256
def lexerPC0800 : Nat := lexerLabels07.2 + itemBytes (lexerLowered08.items.reverse.take 0)
def lexerResolvedChunk0800 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0800 lexerPC0800)
def lexerResolvedNodeChunk0800 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0800.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_943

theorem lexerResolvedChunk0800_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0800 lexerPC0800 = .ok lexerResolvedChunk0800 := by snapshot_rfl
theorem lexerResolvedNodeChunk0800_eq : lexerNodeChunk0800.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk0800 := by snapshot_rfl

#print axioms lexerResolvedChunk0800_eq
end SInline.Stage
