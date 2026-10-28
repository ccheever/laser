import SInline.Stage.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk1300 : List Encode.Item := lexerLowered13.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk1300 : List SymbolicNode := lexerLowered13.nodes.reverse.drop 0 |>.take 256
def lexerPC1300 : Nat := lexerLabels12.2 + itemBytes (lexerLowered13.items.reverse.take 0)
def lexerResolvedChunk1300 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1300 lexerPC1300)
def lexerResolvedNodeChunk1300 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1300.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_946

theorem lexerResolvedChunk1300_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1300 lexerPC1300 = .ok lexerResolvedChunk1300 := by snapshot_rfl
theorem lexerResolvedNodeChunk1300_eq : lexerNodeChunk1300.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk1300 := by snapshot_rfl

#print axioms lexerResolvedChunk1300_eq
end SInline.Stage
