import S4Homes.Recipe.R1.Resolved.F03

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions04 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered04.items.reverse lexerLabels03.2)
def lexerResolvedNodes04 : List NodeBoundary := resolved_nodes%
  (lexerLowered04.nodes.reverse.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_939
def lexerResolvedCalls04 : List CallBoundary := resolved_calls%
  (lexerLowered04.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_939

theorem lexerResolvedInstructions04_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered04.items.reverse lexerLabels03.2 =
      .ok lexerResolvedInstructions04 := by snapshot_rfl

theorem lexerResolvedNodes04_eq :
    lexerLowered04.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes04 := by snapshot_rfl

theorem lexerResolvedCalls04_eq :
    lexerLowered04.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls04 := by snapshot_rfl

theorem lexerByteStep04 : lexerLabels03.2 + itemBytes lexerLowered04.items.reverse = lexerLabels04.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions04_eq
#print axioms lexerResolvedNodes04_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
