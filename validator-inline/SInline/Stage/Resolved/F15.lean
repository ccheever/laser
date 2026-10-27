import SInline.Stage.Resolved.Blocks.F15C00
import SInline.Stage.Resolved.F14

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions15 : List Arm64.Instr := lexerResolvedChunk1500 ++ ([])
def lexerResolvedNodes15 : List NodeBoundary := lexerResolvedNodeChunk1500 ++ ([])
def lexerResolvedCalls15 : List CallBoundary := resolved_calls%
  (lexerLowered15.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_941

theorem lexerItemChunks15 : lexerLowered15.items.reverse = lexerItemChunk1500 ++ ([]) := by snapshot_rfl
theorem lexerNodeChunks15 : lexerLowered15.nodes.reverse = lexerNodeChunk1500 ++ ([]) := by snapshot_rfl

theorem lexerResolvedInstructions15_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered15.items.reverse lexerLabels14.2 = .ok lexerResolvedInstructions15 := by
  rewrite [lexerItemChunks15]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC1500 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk1500_eq]
  rfl

theorem lexerResolvedNodes15_eq : lexerLowered15.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes15 := by
  rewrite [lexerNodeChunks15]
  rewrite [mapM_append_ok lexerResolvedNodeChunk1500_eq]
  rfl

theorem lexerResolvedCalls15_eq : lexerLowered15.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls15 := by snapshot_rfl
theorem lexerByteStep15 : lexerLabels14.2 + itemBytes lexerLowered15.items.reverse = lexerLabels15.2 := by snapshot_rfl
end SInline.Stage
