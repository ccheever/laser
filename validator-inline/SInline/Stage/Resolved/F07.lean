import SInline.Stage.Resolved.Blocks.F07C00
import SInline.Stage.Resolved.F06

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions07 : List Arm64.Instr := lexerResolvedChunk0700 ++ ([])
def lexerResolvedNodes07 : List NodeBoundary := lexerResolvedNodeChunk0700 ++ ([])
def lexerResolvedCalls07 : List CallBoundary := resolved_calls%
  (lexerLowered07.calls.reverse.mapM (resolveCall lexerLabels17.1)) from S4Shape.V2.shapeEmit

theorem lexerItemChunks07 : lexerLowered07.items.reverse = lexerItemChunk0700 ++ ([]) := by snapshot_rfl
theorem lexerNodeChunks07 : lexerLowered07.nodes.reverse = lexerNodeChunk0700 ++ ([]) := by snapshot_rfl

theorem lexerResolvedInstructions07_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered07.items.reverse lexerLabels06.2 = .ok lexerResolvedInstructions07 := by
  rewrite [lexerItemChunks07]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC0700 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk0700_eq]
  rfl

theorem lexerResolvedNodes07_eq : lexerLowered07.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes07 := by
  rewrite [lexerNodeChunks07]
  rewrite [mapM_append_ok lexerResolvedNodeChunk0700_eq]
  rfl

theorem lexerResolvedCalls07_eq : lexerLowered07.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls07 := by snapshot_rfl
theorem lexerByteStep07 : lexerLabels06.2 + itemBytes lexerLowered07.items.reverse = lexerLabels07.2 := by snapshot_rfl
end SInline.Stage
