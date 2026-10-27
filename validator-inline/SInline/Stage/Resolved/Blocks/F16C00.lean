import SInline.Stage.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk1600 : List Encode.Item := lexerLowered16.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk1600 : List SymbolicNode := lexerLowered16.nodes.reverse.drop 0 |>.take 256
def lexerPC1600 : Nat := lexerLabels15.2 + itemBytes (lexerLowered16.items.reverse.take 0)
def lexerResolvedChunk1600 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1600 lexerPC1600)
def lexerResolvedNodeChunk1600 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1600.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_951

theorem lexerResolvedChunk1600_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1600 lexerPC1600 = .ok lexerResolvedChunk1600 := by snapshot_rfl
theorem lexerResolvedNodeChunk1600_eq : lexerNodeChunk1600.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk1600 := by snapshot_rfl

#print axioms lexerResolvedChunk1600_eq
end SInline.Stage
