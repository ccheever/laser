import SInline.Stage.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk1500 : List Encode.Item := lexerLowered15.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk1500 : List SymbolicNode := lexerLowered15.nodes.reverse.drop 0 |>.take 256
def lexerPC1500 : Nat := lexerLabels14.2 + itemBytes (lexerLowered15.items.reverse.take 0)
def lexerResolvedChunk1500 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1500 lexerPC1500)
def lexerResolvedNodeChunk1500 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1500.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_941

theorem lexerResolvedChunk1500_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1500 lexerPC1500 = .ok lexerResolvedChunk1500 := by snapshot_rfl
theorem lexerResolvedNodeChunk1500_eq : lexerNodeChunk1500.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk1500 := by snapshot_rfl

#print axioms lexerResolvedChunk1500_eq
end SInline.Stage
