import S4Homes.Recipe.R1.Resolved.F11

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions12 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered12.items.reverse lexerLabels11.2)
def lexerResolvedNodes12 : List NodeBoundary := resolved_nodes%
  (lexerLowered12.nodes.reverse.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_938
def lexerResolvedCalls12 : List CallBoundary := resolved_calls%
  (lexerLowered12.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_938

theorem lexerResolvedInstructions12_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered12.items.reverse lexerLabels11.2 =
      .ok lexerResolvedInstructions12 := by snapshot_rfl

theorem lexerResolvedNodes12_eq :
    lexerLowered12.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes12 := by snapshot_rfl

theorem lexerResolvedCalls12_eq :
    lexerLowered12.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls12 := by snapshot_rfl

theorem lexerByteStep12 : lexerLabels11.2 + itemBytes lexerLowered12.items.reverse = lexerLabels12.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions12_eq
#print axioms lexerResolvedNodes12_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
