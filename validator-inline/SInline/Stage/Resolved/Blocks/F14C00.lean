import SInline.Stage.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk1400 : List Encode.Item := lexerLowered14.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk1400 : List SymbolicNode := lexerLowered14.nodes.reverse.drop 0 |>.take 256
def lexerPC1400 : Nat := lexerLabels13.2 + itemBytes (lexerLowered14.items.reverse.take 0)
def lexerResolvedChunk1400 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1400 lexerPC1400)
def lexerResolvedNodeChunk1400 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1400.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_947

theorem lexerResolvedChunk1400_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1400 lexerPC1400 = .ok lexerResolvedChunk1400 := by snapshot_rfl
theorem lexerResolvedNodeChunk1400_eq : lexerNodeChunk1400.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk1400 := by snapshot_rfl

#print axioms lexerResolvedChunk1400_eq
end SInline.Stage
