import SInline.Stage.Resolved.Blocks.F01C01
import SInline.Stage.Resolved.F00

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerResolvedInstructions01 : List Arm64.Instr := lexerResolvedChunk0100 ++ (lexerResolvedChunk0101 ++ ([]))
def lexerResolvedNodes01 : List NodeBoundary := lexerResolvedNodeChunk0100 ++ (lexerResolvedNodeChunk0101 ++ ([]))
def lexerResolvedCalls01 : List CallBoundary := resolved_calls%
  (lexerLowered01.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_950

theorem lexerItemChunks01 : lexerLowered01.items.reverse = lexerItemChunk0100 ++ (lexerItemChunk0101 ++ ([])) := by snapshot_rfl
theorem lexerNodeChunks01 : lexerLowered01.nodes.reverse = lexerNodeChunk0100 ++ (lexerNodeChunk0101 ++ ([])) := by snapshot_rfl

theorem lexerResolvedInstructions01_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered01.items.reverse lexerLabels00.2 = .ok lexerResolvedInstructions01 := by
  rewrite [lexerItemChunks01]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC0100 = _
  rewrite [resolveItems_append_ok lexerResolvedChunk0100_eq, lexerPCStep0100, resolveItems_append_ok lexerResolvedChunk0101_eq]
  rfl

theorem lexerResolvedNodes01_eq : lexerLowered01.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes01 := by
  rewrite [lexerNodeChunks01]
  rewrite [mapM_append_ok lexerResolvedNodeChunk0100_eq, mapM_append_ok lexerResolvedNodeChunk0101_eq]
  rfl

theorem lexerResolvedCalls01_eq : lexerLowered01.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls01 := by snapshot_rfl
theorem lexerByteStep01 : lexerLabels00.2 + itemBytes lexerLowered01.items.reverse = lexerLabels01.2 := by snapshot_rfl
end SInline.Stage
