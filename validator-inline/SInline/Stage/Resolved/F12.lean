import SInline.Stage.Resolved.Blocks.F12C01
import SInline.Stage.Resolved.F11

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions12 : List Arm64.Instr := lexerResolvedChunk1200 ++ (lexerResolvedChunk1201 ++ ([]))
def lexerResolvedNodes12 : List NodeBoundary := lexerResolvedNodeChunk1200 ++ (lexerResolvedNodeChunk1201 ++ ([]))
def lexerResolvedCalls12 : List CallBoundary := resolved_calls%
  (lexerLowered12.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_938

theorem lexerItemChunks12 : lexerLowered12.items.reverse = lexerItemChunk1200 ++ (lexerItemChunk1201 ++ ([])) := by snapshot_rfl
theorem lexerNodeChunks12 : lexerLowered12.nodes.reverse = lexerNodeChunk1200 ++ (lexerNodeChunk1201 ++ ([])) := by snapshot_rfl

theorem lexerResolvedInstructions12_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered12.items.reverse lexerLabels11.2 = .ok lexerResolvedInstructions12 := by
  rewrite [lexerItemChunks12]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC1200 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk1200_eq, lexerPCStep1200, resolveItems_append_ok lexerResolvedChunk1201_eq]
  rfl

theorem lexerResolvedNodes12_eq : lexerLowered12.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes12 := by
  rewrite [lexerNodeChunks12]
  rewrite [mapM_append_ok lexerResolvedNodeChunk1200_eq, mapM_append_ok lexerResolvedNodeChunk1201_eq]
  rfl

theorem lexerResolvedCalls12_eq : lexerLowered12.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls12 := by snapshot_rfl
theorem lexerByteStep12 : lexerLabels11.2 + itemBytes lexerLowered12.items.reverse = lexerLabels12.2 := by snapshot_rfl
end SInline.Stage
