import S4Homes.Recipe.R1.Resolved.F01

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions02 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered02.items.reverse lexerLabels01.2)
def lexerResolvedNodes02 : List NodeBoundary := resolved_nodes%
  (lexerLowered02.nodes.reverse.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_942
def lexerResolvedCalls02 : List CallBoundary := resolved_calls%
  (lexerLowered02.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_942

theorem lexerResolvedInstructions02_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered02.items.reverse lexerLabels01.2 =
      .ok lexerResolvedInstructions02 := by snapshot_rfl

theorem lexerResolvedNodes02_eq :
    lexerLowered02.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes02 := by snapshot_rfl

theorem lexerResolvedCalls02_eq :
    lexerLowered02.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls02 := by snapshot_rfl

theorem lexerByteStep02 : lexerLabels01.2 + itemBytes lexerLowered02.items.reverse = lexerLabels02.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions02_eq
#print axioms lexerResolvedNodes02_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
