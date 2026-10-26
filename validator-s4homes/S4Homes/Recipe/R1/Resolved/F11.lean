import S4Homes.Recipe.R1.Resolved.F10

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions11 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered11.items.reverse lexerLabels10.2)
def lexerResolvedNodes11 : List NodeBoundary := resolved_nodes%
  (lexerLowered11.nodes.reverse.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_937
def lexerResolvedCalls11 : List CallBoundary := resolved_calls%
  (lexerLowered11.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_937

theorem lexerResolvedInstructions11_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered11.items.reverse lexerLabels10.2 =
      .ok lexerResolvedInstructions11 := by snapshot_rfl

theorem lexerResolvedNodes11_eq :
    lexerLowered11.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes11 := by snapshot_rfl

theorem lexerResolvedCalls11_eq :
    lexerLowered11.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls11 := by snapshot_rfl

theorem lexerByteStep11 : lexerLabels10.2 + itemBytes lexerLowered11.items.reverse = lexerLabels11.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions11_eq
#print axioms lexerResolvedNodes11_eq
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
