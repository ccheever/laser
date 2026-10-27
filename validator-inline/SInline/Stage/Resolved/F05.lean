import SInline.Stage.Resolved.Blocks.F05C00
import SInline.Stage.Resolved.F04

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions05 : List Arm64.Instr := lexerResolvedChunk0500 ++ ([])
def lexerResolvedNodes05 : List NodeBoundary := lexerResolvedNodeChunk0500 ++ ([])
def lexerResolvedCalls05 : List CallBoundary := resolved_calls%
  (lexerLowered05.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_940

theorem lexerItemChunks05 : lexerLowered05.items.reverse = lexerItemChunk0500 ++ ([]) := by snapshot_rfl
theorem lexerNodeChunks05 : lexerLowered05.nodes.reverse = lexerNodeChunk0500 ++ ([]) := by snapshot_rfl

theorem lexerResolvedInstructions05_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered05.items.reverse lexerLabels04.2 = .ok lexerResolvedInstructions05 := by
  rewrite [lexerItemChunks05]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC0500 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk0500_eq]
  rfl

theorem lexerResolvedNodes05_eq : lexerLowered05.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes05 := by
  rewrite [lexerNodeChunks05]
  rewrite [mapM_append_ok lexerResolvedNodeChunk0500_eq]
  rfl

theorem lexerResolvedCalls05_eq : lexerLowered05.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls05 := by snapshot_rfl
theorem lexerByteStep05 : lexerLabels04.2 + itemBytes lexerLowered05.items.reverse = lexerLabels05.2 := by snapshot_rfl
end SInline.Stage
