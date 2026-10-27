import SInline.Stage.Resolved.Blocks.F17C06

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk1707 : List Encode.Item := lexerLowered17.items.reverse.drop 7168 |>.take 1024
def lexerNodeChunk1707 : List SymbolicNode := lexerLowered17.nodes.reverse.drop 1792 |>.take 256
def lexerPC1707 : Nat := lexerLabels16.2 + itemBytes (lexerLowered17.items.reverse.take 7168)
def lexerResolvedChunk1707 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1707 lexerPC1707)
def lexerResolvedNodeChunk1707 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1707.mapM (resolveNode lexerLabels17.1)) from SInline.inlineScan

theorem lexerResolvedChunk1707_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1707 lexerPC1707 = .ok lexerResolvedChunk1707 := by snapshot_rfl
theorem lexerResolvedNodeChunk1707_eq : lexerNodeChunk1707.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk1707 := by snapshot_rfl
theorem lexerPCStep1706 : lexerPC1706 + itemBytes lexerItemChunk1706 = lexerPC1707 := by snapshot_rfl

#print axioms lexerResolvedChunk1707_eq
end SInline.Stage
