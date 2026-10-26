import S4V2R.Lite.Stage.Resolved.F00

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions01 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered01.items.reverse lexerLabels00.2)
def lexerResolvedNodes01 : List NodeBoundary := resolved_nodes%
  (lexerLowered01.nodes.reverse.mapM (resolveNode lexerLabels17.1)) from LaserFragment.fn_950
def lexerResolvedCalls01 : List CallBoundary := resolved_calls%
  (lexerLowered01.calls.reverse.mapM (resolveCall lexerLabels17.1)) from LaserFragment.fn_950

theorem lexerResolvedInstructions01_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered01.items.reverse lexerLabels00.2 =
      .ok lexerResolvedInstructions01 := by snapshot_rfl

theorem lexerResolvedNodes01_eq :
    lexerLowered01.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes01 := by snapshot_rfl

theorem lexerResolvedCalls01_eq :
    lexerLowered01.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls01 := by snapshot_rfl

theorem lexerByteStep01 : lexerLabels00.2 + itemBytes lexerLowered01.items.reverse = lexerLabels01.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions01_eq
#print axioms lexerResolvedNodes01_eq
end S4V2R.Lite.Stage
