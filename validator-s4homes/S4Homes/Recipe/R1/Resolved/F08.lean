import S4Homes.Recipe.R1.Resolved.F07

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions08 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered08.items.reverse lexerLabels07.2)
def lexerResolvedNodes08 : List NodeBoundary := resolved_nodes%
  (lexerLowered08.nodes.reverse.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_943
def lexerResolvedCalls08 : List CallBoundary := resolved_calls%
  (lexerLowered08.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_943

theorem lexerResolvedInstructions08_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered08.items.reverse lexerLabels07.2 =
      .ok lexerResolvedInstructions08 := by snapshot_rfl

theorem lexerResolvedNodes08_eq :
    lexerLowered08.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes08 := by snapshot_rfl

theorem lexerResolvedCalls08_eq :
    lexerLowered08.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls08 := by snapshot_rfl

theorem lexerByteStep08 : lexerLabels07.2 + itemBytes lexerLowered08.items.reverse = lexerLabels08.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions08_eq
#print axioms lexerResolvedNodes08_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
