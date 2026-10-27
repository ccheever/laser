import SInline.Stage.Resolved.Blocks.F02C00
import SInline.Stage.Resolved.F01

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions02 : List Arm64.Instr := lexerResolvedChunk0200 ++ ([])
def lexerResolvedNodes02 : List NodeBoundary := lexerResolvedNodeChunk0200 ++ ([])
def lexerResolvedCalls02 : List CallBoundary := resolved_calls%
  (lexerLowered02.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_942

theorem lexerItemChunks02 : lexerLowered02.items.reverse = lexerItemChunk0200 ++ ([]) := by snapshot_rfl
theorem lexerNodeChunks02 : lexerLowered02.nodes.reverse = lexerNodeChunk0200 ++ ([]) := by snapshot_rfl

theorem lexerResolvedInstructions02_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered02.items.reverse lexerLabels01.2 = .ok lexerResolvedInstructions02 := by
  rewrite [lexerItemChunks02]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC0200 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk0200_eq]
  rfl

theorem lexerResolvedNodes02_eq : lexerLowered02.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes02 := by
  rewrite [lexerNodeChunks02]
  rewrite [mapM_append_ok lexerResolvedNodeChunk0200_eq]
  rfl

theorem lexerResolvedCalls02_eq : lexerLowered02.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls02 := by snapshot_rfl
theorem lexerByteStep02 : lexerLabels01.2 + itemBytes lexerLowered02.items.reverse = lexerLabels02.2 := by snapshot_rfl
end SInline.Stage
