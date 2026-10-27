import SInline.Stage.Resolved.Blocks.F03C00
import SInline.Stage.Resolved.F02

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions03 : List Arm64.Instr := lexerResolvedChunk0300 ++ ([])
def lexerResolvedNodes03 : List NodeBoundary := lexerResolvedNodeChunk0300 ++ ([])
def lexerResolvedCalls03 : List CallBoundary := resolved_calls%
  (lexerLowered03.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_944

theorem lexerItemChunks03 : lexerLowered03.items.reverse = lexerItemChunk0300 ++ ([]) := by snapshot_rfl
theorem lexerNodeChunks03 : lexerLowered03.nodes.reverse = lexerNodeChunk0300 ++ ([]) := by snapshot_rfl

theorem lexerResolvedInstructions03_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered03.items.reverse lexerLabels02.2 = .ok lexerResolvedInstructions03 := by
  rewrite [lexerItemChunks03]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC0300 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk0300_eq]
  rfl

theorem lexerResolvedNodes03_eq : lexerLowered03.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes03 := by
  rewrite [lexerNodeChunks03]
  rewrite [mapM_append_ok lexerResolvedNodeChunk0300_eq]
  rfl

theorem lexerResolvedCalls03_eq : lexerLowered03.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls03 := by snapshot_rfl
theorem lexerByteStep03 : lexerLabels02.2 + itemBytes lexerLowered03.items.reverse = lexerLabels03.2 := by snapshot_rfl
end SInline.Stage
