import SInline.Stage.ResolvedSupport

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk0300 : List Encode.Item := lexerLowered03.items.reverse.drop 0 |>.take 1024
def lexerNodeChunk0300 : List SymbolicNode := lexerLowered03.nodes.reverse.drop 0 |>.take 256
def lexerPC0300 : Nat := lexerLabels02.2 + itemBytes (lexerLowered03.items.reverse.take 0)
def lexerResolvedChunk0300 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0300 lexerPC0300)
def lexerResolvedNodeChunk0300 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk0300.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_944

theorem lexerResolvedChunk0300_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk0300 lexerPC0300 = .ok lexerResolvedChunk0300 := by snapshot_rfl
theorem lexerResolvedNodeChunk0300_eq : lexerNodeChunk0300.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk0300 := by snapshot_rfl

#print axioms lexerResolvedChunk0300_eq
end SInline.Stage
