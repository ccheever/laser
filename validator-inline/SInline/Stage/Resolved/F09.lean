import SInline.Stage.Resolved.Blocks.F09C00
import SInline.Stage.Resolved.F08

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions09 : List Arm64.Instr := lexerResolvedChunk0900 ++ ([])
def lexerResolvedNodes09 : List NodeBoundary := lexerResolvedNodeChunk0900 ++ ([])
def lexerResolvedCalls09 : List CallBoundary := resolved_calls%
  (lexerLowered09.calls.reverse.mapM (resolveCall lexerLabels17.1)) from S4Shape.V2.shapeIdent

theorem lexerItemChunks09 : lexerLowered09.items.reverse = lexerItemChunk0900 ++ ([]) := by snapshot_rfl
theorem lexerNodeChunks09 : lexerLowered09.nodes.reverse = lexerNodeChunk0900 ++ ([]) := by snapshot_rfl

theorem lexerResolvedInstructions09_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered09.items.reverse lexerLabels08.2 = .ok lexerResolvedInstructions09 := by
  rewrite [lexerItemChunks09]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC0900 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk0900_eq]
  rfl

theorem lexerResolvedNodes09_eq : lexerLowered09.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes09 := by
  rewrite [lexerNodeChunks09]
  rewrite [mapM_append_ok lexerResolvedNodeChunk0900_eq]
  rfl

theorem lexerResolvedCalls09_eq : lexerLowered09.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls09 := by snapshot_rfl
theorem lexerByteStep09 : lexerLabels08.2 + itemBytes lexerLowered09.items.reverse = lexerLabels09.2 := by snapshot_rfl
end SInline.Stage
