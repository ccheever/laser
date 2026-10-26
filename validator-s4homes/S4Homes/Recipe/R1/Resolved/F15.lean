import S4Homes.Recipe.R1.Resolved.F14

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions15 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered15.items.reverse lexerLabels14.2)
def lexerResolvedNodes15 : List NodeBoundary := resolved_nodes%
  (lexerLowered15.nodes.reverse.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_941
def lexerResolvedCalls15 : List CallBoundary := resolved_calls%
  (lexerLowered15.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_941

theorem lexerResolvedInstructions15_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered15.items.reverse lexerLabels14.2 =
      .ok lexerResolvedInstructions15 := by snapshot_rfl

theorem lexerResolvedNodes15_eq :
    lexerLowered15.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes15 := by snapshot_rfl

theorem lexerResolvedCalls15_eq :
    lexerLowered15.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls15 := by snapshot_rfl

theorem lexerByteStep15 : lexerLabels14.2 + itemBytes lexerLowered15.items.reverse = lexerLabels15.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions15_eq
#print axioms lexerResolvedNodes15_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
