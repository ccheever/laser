import SInline.Stage.Resolved.Blocks.F12C00

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerItemChunk1201 : List Encode.Item := lexerLowered12.items.reverse.drop 1024 |>.take 1024
def lexerNodeChunk1201 : List SymbolicNode := lexerLowered12.nodes.reverse.drop 256 |>.take 256
def lexerPC1201 : Nat := lexerLabels11.2 + itemBytes (lexerLowered12.items.reverse.take 1024)
def lexerResolvedChunk1201 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1201 lexerPC1201)
def lexerResolvedNodeChunk1201 : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk1201.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_938

theorem lexerResolvedChunk1201_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk1201 lexerPC1201 = .ok lexerResolvedChunk1201 := by snapshot_rfl
theorem lexerResolvedNodeChunk1201_eq : lexerNodeChunk1201.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk1201 := by snapshot_rfl
theorem lexerPCStep1200 : lexerPC1200 + itemBytes lexerItemChunk1200 = lexerPC1201 := by snapshot_rfl

#print axioms lexerResolvedChunk1201_eq
end SInline.Stage
