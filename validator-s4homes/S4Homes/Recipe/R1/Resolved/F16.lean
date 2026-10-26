import S4Homes.Recipe.R1.Resolved.F15

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions16 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered16.items.reverse lexerLabels15.2)
def lexerResolvedNodes16 : List NodeBoundary := resolved_nodes%
  (lexerLowered16.nodes.reverse.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_951
def lexerResolvedCalls16 : List CallBoundary := resolved_calls%
  (lexerLowered16.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_951

theorem lexerResolvedInstructions16_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered16.items.reverse lexerLabels15.2 =
      .ok lexerResolvedInstructions16 := by snapshot_rfl

theorem lexerResolvedNodes16_eq :
    lexerLowered16.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes16 := by snapshot_rfl

theorem lexerResolvedCalls16_eq :
    lexerLowered16.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls16 := by snapshot_rfl

theorem lexerByteStep16 : lexerLabels15.2 + itemBytes lexerLowered16.items.reverse = lexerLabels16.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions16_eq
#print axioms lexerResolvedNodes16_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
