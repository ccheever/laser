import S4Homes.Recipe.R1.Resolved.F02

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions03 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered03.items.reverse lexerLabels02.2)
def lexerResolvedNodes03 : List NodeBoundary := resolved_nodes%
  (lexerLowered03.nodes.reverse.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_944
def lexerResolvedCalls03 : List CallBoundary := resolved_calls%
  (lexerLowered03.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_944

theorem lexerResolvedInstructions03_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered03.items.reverse lexerLabels02.2 =
      .ok lexerResolvedInstructions03 := by snapshot_rfl

theorem lexerResolvedNodes03_eq :
    lexerLowered03.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes03 := by snapshot_rfl

theorem lexerResolvedCalls03_eq :
    lexerLowered03.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls03 := by snapshot_rfl

theorem lexerByteStep03 : lexerLabels02.2 + itemBytes lexerLowered03.items.reverse = lexerLabels03.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions03_eq
#print axioms lexerResolvedNodes03_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
