import SInline.Stage.Resolved.Blocks.F04C00
import SInline.Stage.Resolved.F03

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions04 : List Arm64.Instr := lexerResolvedChunk0400 ++ ([])
def lexerResolvedNodes04 : List NodeBoundary := lexerResolvedNodeChunk0400 ++ ([])
def lexerResolvedCalls04 : List CallBoundary := resolved_calls%
  (lexerLowered04.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_939

theorem lexerItemChunks04 : lexerLowered04.items.reverse = lexerItemChunk0400 ++ ([]) := by snapshot_rfl
theorem lexerNodeChunks04 : lexerLowered04.nodes.reverse = lexerNodeChunk0400 ++ ([]) := by snapshot_rfl

theorem lexerResolvedInstructions04_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered04.items.reverse lexerLabels03.2 = .ok lexerResolvedInstructions04 := by
  rewrite [lexerItemChunks04]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC0400 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk0400_eq]
  rfl

theorem lexerResolvedNodes04_eq : lexerLowered04.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes04 := by
  rewrite [lexerNodeChunks04]
  rewrite [mapM_append_ok lexerResolvedNodeChunk0400_eq]
  rfl

theorem lexerResolvedCalls04_eq : lexerLowered04.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls04 := by snapshot_rfl
theorem lexerByteStep04 : lexerLabels03.2 + itemBytes lexerLowered04.items.reverse = lexerLabels04.2 := by snapshot_rfl
end SInline.Stage
