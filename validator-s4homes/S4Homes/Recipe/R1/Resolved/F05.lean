import S4Homes.Recipe.R1.Resolved.F04

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions05 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered05.items.reverse lexerLabels04.2)
def lexerResolvedNodes05 : List NodeBoundary := resolved_nodes%
  (lexerLowered05.nodes.reverse.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_940
def lexerResolvedCalls05 : List CallBoundary := resolved_calls%
  (lexerLowered05.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_940

theorem lexerResolvedInstructions05_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered05.items.reverse lexerLabels04.2 =
      .ok lexerResolvedInstructions05 := by snapshot_rfl

theorem lexerResolvedNodes05_eq :
    lexerLowered05.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes05 := by snapshot_rfl

theorem lexerResolvedCalls05_eq :
    lexerLowered05.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls05 := by snapshot_rfl

theorem lexerByteStep05 : lexerLabels04.2 + itemBytes lexerLowered05.items.reverse = lexerLabels05.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions05_eq
#print axioms lexerResolvedNodes05_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
