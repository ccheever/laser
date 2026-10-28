import SInline.Stage.Resolved.Blocks.F17C07

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk1708 : List Encode.Item := lexerLowered17.items.reverse.drop 8192 |>.take 1024
def lexerNodeChunk1708 : List SymbolicNode := lexerLowered17.nodes.reverse.drop 2048 |>.take 256
def lexerPC1708 : Nat := lexerLabels16.2 + itemBytes (lexerLowered17.items.reverse.take 8192)
def lexerResolvedChunk1708 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1708 lexerPC1708)
def lexerResolvedNodeChunk1708 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1708.mapM (resolveNode lexerLabels17.1)) from SInline.inlineScan

theorem lexerResolvedChunk1708_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1708 lexerPC1708 = .ok lexerResolvedChunk1708 := by snapshot_rfl
theorem lexerResolvedNodeChunk1708_eq : lexerNodeChunk1708.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk1708 := by snapshot_rfl
theorem lexerPCStep1707 : lexerPC1707 + itemBytes lexerItemChunk1707 = lexerPC1708 := by snapshot_rfl

#print axioms lexerResolvedChunk1708_eq
end SInline.Stage
