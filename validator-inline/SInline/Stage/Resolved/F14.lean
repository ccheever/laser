import SInline.Stage.Resolved.Blocks.F14C01
import SInline.Stage.Resolved.F13

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions14 : List Arm64.Instr := lexerResolvedChunk1400 ++ (lexerResolvedChunk1401 ++ ([]))
def lexerResolvedNodes14 : List NodeBoundary := lexerResolvedNodeChunk1400 ++ (lexerResolvedNodeChunk1401 ++ ([]))
def lexerResolvedCalls14 : List CallBoundary := resolved_calls%
  (lexerLowered14.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_947

theorem lexerItemChunks14 : lexerLowered14.items.reverse = lexerItemChunk1400 ++ (lexerItemChunk1401 ++ ([])) := by snapshot_rfl
theorem lexerNodeChunks14 : lexerLowered14.nodes.reverse = lexerNodeChunk1400 ++ (lexerNodeChunk1401 ++ ([])) := by snapshot_rfl

theorem lexerResolvedInstructions14_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered14.items.reverse lexerLabels13.2 = .ok lexerResolvedInstructions14 := by
  rewrite [lexerItemChunks14]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC1400 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk1400_eq, lexerPCStep1400, resolveItems_append_ok lexerResolvedChunk1401_eq]
  rfl

theorem lexerResolvedNodes14_eq : lexerLowered14.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes14 := by
  rewrite [lexerNodeChunks14]
  rewrite [mapM_append_ok lexerResolvedNodeChunk1400_eq, mapM_append_ok lexerResolvedNodeChunk1401_eq]
  rfl

theorem lexerResolvedCalls14_eq : lexerLowered14.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls14 := by snapshot_rfl
theorem lexerByteStep14 : lexerLabels13.2 + itemBytes lexerLowered14.items.reverse = lexerLabels14.2 := by snapshot_rfl
end SInline.Stage
