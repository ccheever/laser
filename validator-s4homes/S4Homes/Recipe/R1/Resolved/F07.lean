import S4Homes.Recipe.R1.Resolved.F06

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions07 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered07.items.reverse lexerLabels06.2)
def lexerResolvedNodes07 : List NodeBoundary := resolved_nodes%
  (lexerLowered07.nodes.reverse.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_933
def lexerResolvedCalls07 : List CallBoundary := resolved_calls%
  (lexerLowered07.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_933

theorem lexerResolvedInstructions07_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered07.items.reverse lexerLabels06.2 =
      .ok lexerResolvedInstructions07 := by snapshot_rfl

theorem lexerResolvedNodes07_eq :
    lexerLowered07.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes07 := by snapshot_rfl

theorem lexerResolvedCalls07_eq :
    lexerLowered07.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls07 := by snapshot_rfl

theorem lexerByteStep07 : lexerLabels06.2 + itemBytes lexerLowered07.items.reverse = lexerLabels07.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions07_eq
#print axioms lexerResolvedNodes07_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
