import S4Homes.Recipe.R1.Resolved.F13

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions14 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered14.items.reverse lexerLabels13.2)
def lexerResolvedNodes14 : List NodeBoundary := resolved_nodes%
  (lexerLowered14.nodes.reverse.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_947
def lexerResolvedCalls14 : List CallBoundary := resolved_calls%
  (lexerLowered14.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_947

theorem lexerResolvedInstructions14_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered14.items.reverse lexerLabels13.2 =
      .ok lexerResolvedInstructions14 := by snapshot_rfl

theorem lexerResolvedNodes14_eq :
    lexerLowered14.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes14 := by snapshot_rfl

theorem lexerResolvedCalls14_eq :
    lexerLowered14.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls14 := by snapshot_rfl

theorem lexerByteStep14 : lexerLabels13.2 + itemBytes lexerLowered14.items.reverse = lexerLabels14.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions14_eq
#print axioms lexerResolvedNodes14_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
