import S4Homes.Recipe.R1.Resolved.F12

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions13 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered13.items.reverse lexerLabels12.2)
def lexerResolvedNodes13 : List NodeBoundary := resolved_nodes%
  (lexerLowered13.nodes.reverse.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_946
def lexerResolvedCalls13 : List CallBoundary := resolved_calls%
  (lexerLowered13.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_946

theorem lexerResolvedInstructions13_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered13.items.reverse lexerLabels12.2 =
      .ok lexerResolvedInstructions13 := by snapshot_rfl

theorem lexerResolvedNodes13_eq :
    lexerLowered13.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes13 := by snapshot_rfl

theorem lexerResolvedCalls13_eq :
    lexerLowered13.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls13 := by snapshot_rfl

theorem lexerByteStep13 : lexerLabels12.2 + itemBytes lexerLowered13.items.reverse = lexerLabels13.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions13_eq
#print axioms lexerResolvedNodes13_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
