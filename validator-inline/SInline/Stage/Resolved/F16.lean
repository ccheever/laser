import SInline.Stage.Resolved.Blocks.F16C00
import SInline.Stage.Resolved.F15

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions16 : List Arm64.Instr := lexerResolvedChunk1600 ++ ([])
def lexerResolvedNodes16 : List NodeBoundary := lexerResolvedNodeChunk1600 ++ ([])
def lexerResolvedCalls16 : List CallBoundary := resolved_calls%
  (lexerLowered16.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_951

theorem lexerItemChunks16 : lexerLowered16.items.reverse = lexerItemChunk1600 ++ ([]) := by snapshot_rfl
theorem lexerNodeChunks16 : lexerLowered16.nodes.reverse = lexerNodeChunk1600 ++ ([]) := by snapshot_rfl

theorem lexerResolvedInstructions16_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered16.items.reverse lexerLabels15.2 = .ok lexerResolvedInstructions16 := by
  rewrite [lexerItemChunks16]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC1600 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk1600_eq]
  rfl

theorem lexerResolvedNodes16_eq : lexerLowered16.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes16 := by
  rewrite [lexerNodeChunks16]
  rewrite [mapM_append_ok lexerResolvedNodeChunk1600_eq]
  rfl

theorem lexerResolvedCalls16_eq : lexerLowered16.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls16 := by snapshot_rfl
theorem lexerByteStep16 : lexerLabels15.2 + itemBytes lexerLowered16.items.reverse = lexerLabels16.2 := by snapshot_rfl
end SInline.Stage
