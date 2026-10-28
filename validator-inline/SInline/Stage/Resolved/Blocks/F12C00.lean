import SInline.Stage.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk1200 : List Encode.Item := lexerLowered12.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk1200 : List SymbolicNode := lexerLowered12.nodes.reverse.drop 0 |>.take 256
def lexerPC1200 : Nat := lexerLabels11.2 + itemBytes (lexerLowered12.items.reverse.take 0)
def lexerResolvedChunk1200 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1200 lexerPC1200)
def lexerResolvedNodeChunk1200 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1200.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_938

theorem lexerResolvedChunk1200_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1200 lexerPC1200 = .ok lexerResolvedChunk1200 := by snapshot_rfl
theorem lexerResolvedNodeChunk1200_eq : lexerNodeChunk1200.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk1200 := by snapshot_rfl

#print axioms lexerResolvedChunk1200_eq
end SInline.Stage
