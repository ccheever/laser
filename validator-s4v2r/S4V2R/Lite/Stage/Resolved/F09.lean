import S4V2R.Lite.Stage.Resolved.F08

-- @ref LLP 0002.003#34-producers — kernel-check this function's resolved instructions and boundaries.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedInstructions09 : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered09.items.reverse lexerLabels08.2)
def lexerResolvedNodes09 : List NodeBoundary := resolved_nodes%
  (lexerLowered09.nodes.reverse.mapM (resolveNode lexerLabels17.1)) from S4Shape.V2.compilationIdent
def lexerResolvedCalls09 : List CallBoundary := resolved_calls%
  (lexerLowered09.calls.reverse.mapM (resolveCall lexerLabels17.1)) from S4Shape.V2.compilationIdent

theorem lexerResolvedInstructions09_eq :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered09.items.reverse lexerLabels08.2 =
      .ok lexerResolvedInstructions09 := by snapshot_rfl

theorem lexerResolvedNodes09_eq :
    lexerLowered09.nodes.reverse.mapM (resolveNode lexerLabels17.1) =
      .ok lexerResolvedNodes09 := by snapshot_rfl

theorem lexerResolvedCalls09_eq :
    lexerLowered09.calls.reverse.mapM (resolveCall lexerLabels17.1) =
      .ok lexerResolvedCalls09 := by snapshot_rfl

theorem lexerByteStep09 : lexerLabels08.2 + itemBytes lexerLowered09.items.reverse = lexerLabels09.2 := by
  snapshot_rfl

#print axioms lexerResolvedInstructions09_eq
#print axioms lexerResolvedNodes09_eq
end S4V2R.Lite.Stage
