import SInline.Stage.Resolved.Blocks.F11C00
import SInline.Stage.Resolved.F10

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions11 : List Arm64.Instr := lexerResolvedChunk1100 ++ ([])
def lexerResolvedNodes11 : List NodeBoundary := lexerResolvedNodeChunk1100 ++ ([])
def lexerResolvedCalls11 : List CallBoundary := resolved_calls%
  (lexerLowered11.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_937

theorem lexerItemChunks11 : lexerLowered11.items.reverse = lexerItemChunk1100 ++ ([]) := by snapshot_rfl
theorem lexerNodeChunks11 : lexerLowered11.nodes.reverse = lexerNodeChunk1100 ++ ([]) := by snapshot_rfl

theorem lexerResolvedInstructions11_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered11.items.reverse lexerLabels10.2 = .ok lexerResolvedInstructions11 := by
  rewrite [lexerItemChunks11]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC1100 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk1100_eq]
  rfl

theorem lexerResolvedNodes11_eq : lexerLowered11.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes11 := by
  rewrite [lexerNodeChunks11]
  rewrite [mapM_append_ok lexerResolvedNodeChunk1100_eq]
  rfl

theorem lexerResolvedCalls11_eq : lexerLowered11.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls11 := by snapshot_rfl
theorem lexerByteStep11 : lexerLabels10.2 + itemBytes lexerLowered11.items.reverse = lexerLabels11.2 := by snapshot_rfl
end SInline.Stage
