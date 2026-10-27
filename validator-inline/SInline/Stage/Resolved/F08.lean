import SInline.Stage.Resolved.Blocks.F08C00
import SInline.Stage.Resolved.F07

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions08 : List Arm64.Instr := lexerResolvedChunk0800 ++ ([])
def lexerResolvedNodes08 : List NodeBoundary := lexerResolvedNodeChunk0800 ++ ([])
def lexerResolvedCalls08 : List CallBoundary := resolved_calls%
  (lexerLowered08.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_943

theorem lexerItemChunks08 : lexerLowered08.items.reverse = lexerItemChunk0800 ++ ([]) := by snapshot_rfl
theorem lexerNodeChunks08 : lexerLowered08.nodes.reverse = lexerNodeChunk0800 ++ ([]) := by snapshot_rfl

theorem lexerResolvedInstructions08_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered08.items.reverse lexerLabels07.2 = .ok lexerResolvedInstructions08 := by
  rewrite [lexerItemChunks08]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC0800 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk0800_eq]
  rfl

theorem lexerResolvedNodes08_eq : lexerLowered08.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes08 := by
  rewrite [lexerNodeChunks08]
  rewrite [mapM_append_ok lexerResolvedNodeChunk0800_eq]
  rfl

theorem lexerResolvedCalls08_eq : lexerLowered08.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls08 := by snapshot_rfl
theorem lexerByteStep08 : lexerLabels07.2 + itemBytes lexerLowered08.items.reverse = lexerLabels08.2 := by snapshot_rfl
end SInline.Stage
