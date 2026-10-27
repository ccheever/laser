import SInline.Stage.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk1100 : List Encode.Item := lexerLowered11.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk1100 : List SymbolicNode := lexerLowered11.nodes.reverse.drop 0 |>.take 256
def lexerPC1100 : Nat := lexerLabels10.2 + itemBytes (lexerLowered11.items.reverse.take 0)
def lexerResolvedChunk1100 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1100 lexerPC1100)
def lexerResolvedNodeChunk1100 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1100.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_937

theorem lexerResolvedChunk1100_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1100 lexerPC1100 = .ok lexerResolvedChunk1100 := by snapshot_rfl
theorem lexerResolvedNodeChunk1100_eq : lexerNodeChunk1100.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk1100 := by snapshot_rfl

#print axioms lexerResolvedChunk1100_eq
end SInline.Stage
