import SInline.Stage.Resolved.Blocks.F13C00
import SInline.Stage.Resolved.F12

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions13 : List Arm64.Instr := lexerResolvedChunk1300 ++ ([])
def lexerResolvedNodes13 : List NodeBoundary := lexerResolvedNodeChunk1300 ++ ([])
def lexerResolvedCalls13 : List CallBoundary := resolved_calls%
  (lexerLowered13.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_946

theorem lexerItemChunks13 : lexerLowered13.items.reverse = lexerItemChunk1300 ++ ([]) := by snapshot_rfl
theorem lexerNodeChunks13 : lexerLowered13.nodes.reverse = lexerNodeChunk1300 ++ ([]) := by snapshot_rfl

theorem lexerResolvedInstructions13_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered13.items.reverse lexerLabels12.2 = .ok lexerResolvedInstructions13 := by
  rewrite [lexerItemChunks13]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC1300 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk1300_eq]
  rfl

theorem lexerResolvedNodes13_eq : lexerLowered13.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes13 := by
  rewrite [lexerNodeChunks13]
  rewrite [mapM_append_ok lexerResolvedNodeChunk1300_eq]
  rfl

theorem lexerResolvedCalls13_eq : lexerLowered13.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls13 := by snapshot_rfl
theorem lexerByteStep13 : lexerLabels12.2 + itemBytes lexerLowered13.items.reverse = lexerLabels13.2 := by snapshot_rfl
end SInline.Stage
