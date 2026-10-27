import SInline.Stage.Resolved.Blocks.F14C00

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk1401 : List Encode.Item := lexerLowered14.items.reverse.drop 1024 |>.take 1024
def lexerNodeChunk1401 : List SymbolicNode := lexerLowered14.nodes.reverse.drop 256 |>.take 256
def lexerPC1401 : Nat := lexerLabels13.2 + itemBytes (lexerLowered14.items.reverse.take 1024)
def lexerResolvedChunk1401 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1401 lexerPC1401)
def lexerResolvedNodeChunk1401 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1401.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_947

theorem lexerResolvedChunk1401_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1401 lexerPC1401 = .ok lexerResolvedChunk1401 := by snapshot_rfl
theorem lexerResolvedNodeChunk1401_eq : lexerNodeChunk1401.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk1401 := by snapshot_rfl
theorem lexerPCStep1400 : lexerPC1400 + itemBytes lexerItemChunk1400 = lexerPC1401 := by snapshot_rfl

#print axioms lexerResolvedChunk1401_eq
end SInline.Stage
