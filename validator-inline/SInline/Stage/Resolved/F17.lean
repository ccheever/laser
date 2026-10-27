import SInline.Stage.Resolved.Blocks.F17C08
import SInline.Stage.Resolved.F16

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions17 : List Arm64.Instr := lexerResolvedChunk1700 ++ (lexerResolvedChunk1701 ++ (lexerResolvedChunk1702 ++ (lexerResolvedChunk1703 ++ (lexerResolvedChunk1704 ++ (lexerResolvedChunk1705 ++ (lexerResolvedChunk1706 ++ (lexerResolvedChunk1707 ++ (lexerResolvedChunk1708 ++ ([])))))))))
def lexerResolvedNodes17 : List NodeBoundary := lexerResolvedNodeChunk1700 ++ (lexerResolvedNodeChunk1701 ++ (lexerResolvedNodeChunk1702 ++ (lexerResolvedNodeChunk1703 ++ (lexerResolvedNodeChunk1704 ++ (lexerResolvedNodeChunk1705 ++ (lexerResolvedNodeChunk1706 ++ (lexerResolvedNodeChunk1707 ++ (lexerResolvedNodeChunk1708 ++ ([])))))))))
def lexerResolvedCalls17 : List CallBoundary := resolved_calls%
  (lexerLowered17.calls.reverse.mapM (resolveCall lexerLabels17.1)) from SInline.inlineScan

theorem lexerItemChunks17 : lexerLowered17.items.reverse = lexerItemChunk1700 ++ (lexerItemChunk1701 ++ (lexerItemChunk1702 ++ (lexerItemChunk1703 ++ (lexerItemChunk1704 ++ (lexerItemChunk1705 ++ (lexerItemChunk1706 ++ (lexerItemChunk1707 ++ (lexerItemChunk1708 ++ ([]))))))))) := by snapshot_rfl
theorem lexerNodeChunks17 : lexerLowered17.nodes.reverse = lexerNodeChunk1700 ++ (lexerNodeChunk1701 ++ (lexerNodeChunk1702 ++ (lexerNodeChunk1703 ++ (lexerNodeChunk1704 ++ (lexerNodeChunk1705 ++ (lexerNodeChunk1706 ++ (lexerNodeChunk1707 ++ (lexerNodeChunk1708 ++ ([]))))))))) := by snapshot_rfl

theorem lexerResolvedInstructions17_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered17.items.reverse lexerLabels16.2 = .ok lexerResolvedInstructions17 := by
  rewrite [lexerItemChunks17]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC1700 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk1700_eq, lexerPCStep1700, resolveItems_append_ok lexerResolvedChunk1701_eq, lexerPCStep1701, resolveItems_append_ok lexerResolvedChunk1702_eq, lexerPCStep1702, resolveItems_append_ok lexerResolvedChunk1703_eq, lexerPCStep1703, resolveItems_append_ok lexerResolvedChunk1704_eq, lexerPCStep1704, resolveItems_append_ok lexerResolvedChunk1705_eq, lexerPCStep1705, resolveItems_append_ok lexerResolvedChunk1706_eq, lexerPCStep1706, resolveItems_append_ok lexerResolvedChunk1707_eq, lexerPCStep1707, resolveItems_append_ok lexerResolvedChunk1708_eq]
  rfl

theorem lexerResolvedNodes17_eq : lexerLowered17.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes17 := by
  rewrite [lexerNodeChunks17]
  rewrite [mapM_append_ok lexerResolvedNodeChunk1700_eq, mapM_append_ok lexerResolvedNodeChunk1701_eq, mapM_append_ok lexerResolvedNodeChunk1702_eq, mapM_append_ok lexerResolvedNodeChunk1703_eq, mapM_append_ok lexerResolvedNodeChunk1704_eq, mapM_append_ok lexerResolvedNodeChunk1705_eq, mapM_append_ok lexerResolvedNodeChunk1706_eq, mapM_append_ok lexerResolvedNodeChunk1707_eq, mapM_append_ok lexerResolvedNodeChunk1708_eq]
  rfl

theorem lexerResolvedCalls17_eq : lexerLowered17.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls17 := by snapshot_rfl
theorem lexerByteStep17 : lexerLabels16.2 + itemBytes lexerLowered17.items.reverse = lexerLabels17.2 := by snapshot_rfl
end SInline.Stage
