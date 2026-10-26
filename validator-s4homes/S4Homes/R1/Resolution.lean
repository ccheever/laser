import S4Homes.R1.Resolved.F17

-- @ref LLP 0002.003#34-producers — assemble resolution without repeating label-map construction.
namespace Validator.Lower.FragmentV1.S4Homes.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerResolvedData : Resolved :=
  ⟨lexerResolvedInstructions00 ++ (lexerResolvedInstructions01 ++ (lexerResolvedInstructions02 ++ (lexerResolvedInstructions03 ++ (lexerResolvedInstructions04 ++ (lexerResolvedInstructions05 ++ (lexerResolvedInstructions06 ++ (lexerResolvedInstructions07 ++ (lexerResolvedInstructions08 ++ (lexerResolvedInstructions09 ++ (lexerResolvedInstructions10 ++ (lexerResolvedInstructions11 ++ (lexerResolvedInstructions12 ++ (lexerResolvedInstructions13 ++ (lexerResolvedInstructions14 ++ (lexerResolvedInstructions15 ++ (lexerResolvedInstructions16 ++ (lexerResolvedInstructions17 ++ ([])))))))))))))))))),
  lexerResolvedNodes00 ++ (lexerResolvedNodes01 ++ (lexerResolvedNodes02 ++ (lexerResolvedNodes03 ++ (lexerResolvedNodes04 ++ (lexerResolvedNodes05 ++ (lexerResolvedNodes06 ++ (lexerResolvedNodes07 ++ (lexerResolvedNodes08 ++ (lexerResolvedNodes09 ++ (lexerResolvedNodes10 ++ (lexerResolvedNodes11 ++ (lexerResolvedNodes12 ++ (lexerResolvedNodes13 ++ (lexerResolvedNodes14 ++ (lexerResolvedNodes15 ++ (lexerResolvedNodes16 ++ (lexerResolvedNodes17 ++ ([])))))))))))))))))),
  lexerResolvedCalls00 ++ (lexerResolvedCalls01 ++ (lexerResolvedCalls02 ++ (lexerResolvedCalls03 ++ (lexerResolvedCalls04 ++ (lexerResolvedCalls05 ++ (lexerResolvedCalls06 ++ (lexerResolvedCalls07 ++ (lexerResolvedCalls08 ++ (lexerResolvedCalls09 ++ (lexerResolvedCalls10 ++ (lexerResolvedCalls11 ++ (lexerResolvedCalls12 ++ (lexerResolvedCalls13 ++ (lexerResolvedCalls14 ++ (lexerResolvedCalls15 ++ (lexerResolvedCalls16 ++ (lexerResolvedCalls17 ++ ([]))))))))))))))))))⟩

theorem lexer_resolved_instructions :
    resolveItems lexerLabels17.1 lexerAllLabels.1 lexerSymbolic.items 0 =
      .ok lexerResolvedData.instructions := by
  unfold lexerSymbolic
  simp only [appendFunction]
  rewrite [resolveItems_append_ok lexerResolvedInstructions00_eq, lexerByteStep00,
    resolveItems_append_ok lexerResolvedInstructions01_eq, lexerByteStep01,
    resolveItems_append_ok lexerResolvedInstructions02_eq, lexerByteStep02,
    resolveItems_append_ok lexerResolvedInstructions03_eq, lexerByteStep03,
    resolveItems_append_ok lexerResolvedInstructions04_eq, lexerByteStep04,
    resolveItems_append_ok lexerResolvedInstructions05_eq, lexerByteStep05,
    resolveItems_append_ok lexerResolvedInstructions06_eq, lexerByteStep06,
    resolveItems_append_ok lexerResolvedInstructions07_eq, lexerByteStep07,
    resolveItems_append_ok lexerResolvedInstructions08_eq, lexerByteStep08,
    resolveItems_append_ok lexerResolvedInstructions09_eq, lexerByteStep09,
    resolveItems_append_ok lexerResolvedInstructions10_eq, lexerByteStep10,
    resolveItems_append_ok lexerResolvedInstructions11_eq, lexerByteStep11,
    resolveItems_append_ok lexerResolvedInstructions12_eq, lexerByteStep12,
    resolveItems_append_ok lexerResolvedInstructions13_eq, lexerByteStep13,
    resolveItems_append_ok lexerResolvedInstructions14_eq, lexerByteStep14,
    resolveItems_append_ok lexerResolvedInstructions15_eq, lexerByteStep15,
    resolveItems_append_ok lexerResolvedInstructions16_eq, lexerByteStep16,
    resolveItems_append_ok lexerResolvedInstructions17_eq, lexerByteStep17]
  rfl

theorem lexer_resolved_nodes : lexerSymbolic.nodes.mapM (resolveNode lexerLabels17.1) =
    .ok lexerResolvedData.nodes := by
  unfold lexerSymbolic
  simp only [appendFunction]
  rewrite [mapM_append_ok lexerResolvedNodes00_eq,
    mapM_append_ok lexerResolvedNodes01_eq,
    mapM_append_ok lexerResolvedNodes02_eq,
    mapM_append_ok lexerResolvedNodes03_eq,
    mapM_append_ok lexerResolvedNodes04_eq,
    mapM_append_ok lexerResolvedNodes05_eq,
    mapM_append_ok lexerResolvedNodes06_eq,
    mapM_append_ok lexerResolvedNodes07_eq,
    mapM_append_ok lexerResolvedNodes08_eq,
    mapM_append_ok lexerResolvedNodes09_eq,
    mapM_append_ok lexerResolvedNodes10_eq,
    mapM_append_ok lexerResolvedNodes11_eq,
    mapM_append_ok lexerResolvedNodes12_eq,
    mapM_append_ok lexerResolvedNodes13_eq,
    mapM_append_ok lexerResolvedNodes14_eq,
    mapM_append_ok lexerResolvedNodes15_eq,
    mapM_append_ok lexerResolvedNodes16_eq,
    mapM_append_ok lexerResolvedNodes17_eq]
  rfl

theorem lexer_resolved_calls : lexerSymbolic.calls.mapM (resolveCall lexerLabels17.1) =
    .ok lexerResolvedData.calls := by
  unfold lexerSymbolic
  simp only [appendFunction]
  rewrite [mapM_append_ok lexerResolvedCalls00_eq,
    mapM_append_ok lexerResolvedCalls01_eq,
    mapM_append_ok lexerResolvedCalls02_eq,
    mapM_append_ok lexerResolvedCalls03_eq,
    mapM_append_ok lexerResolvedCalls04_eq,
    mapM_append_ok lexerResolvedCalls05_eq,
    mapM_append_ok lexerResolvedCalls06_eq,
    mapM_append_ok lexerResolvedCalls07_eq,
    mapM_append_ok lexerResolvedCalls08_eq,
    mapM_append_ok lexerResolvedCalls09_eq,
    mapM_append_ok lexerResolvedCalls10_eq,
    mapM_append_ok lexerResolvedCalls11_eq,
    mapM_append_ok lexerResolvedCalls12_eq,
    mapM_append_ok lexerResolvedCalls13_eq,
    mapM_append_ok lexerResolvedCalls14_eq,
    mapM_append_ok lexerResolvedCalls15_eq,
    mapM_append_ok lexerResolvedCalls16_eq,
    mapM_append_ok lexerResolvedCalls17_eq]
  rfl

theorem resolveSymbolic_of_parts (p : Program) (symbolic : BuildState)
    (next : Labels × Nat) (pools : Encode.Pools) (all : Labels) (resolved : Resolved)
    (hg : gatherLabels symbolic.items 0 {} = .ok next)
    (hp : Encode.placePools p.constants next.2 = .ok pools)
    (ha : withPools next.1 pools.offsets = .ok all)
    (hi : resolveItems next.1 all symbolic.items 0 = .ok resolved.instructions)
    (hn : symbolic.nodes.mapM (resolveNode next.1) = .ok resolved.nodes)
    (hc : symbolic.calls.mapM (resolveCall next.1) = .ok resolved.calls) :
    resolveSymbolic p symbolic = .ok resolved := by
  cases next with
  | mk labels bytes =>
    simp only [resolveSymbolic, hg, hp, ha, hi, hn, hc, bind, Except.bind, pure, Except.pure]

theorem lexer_resolved : resolveSymbolic lexerS3 lexerSymbolic = .ok lexerResolvedData :=
  resolveSymbolic_of_parts lexerS3 lexerSymbolic lexerLabels17 lexerPools lexerAllLabels.1
    lexerResolvedData lexer_labels lexer_pools lexer_allLabels lexer_resolved_instructions
    lexer_resolved_nodes lexer_resolved_calls

#print axioms lexer_resolved
end Validator.Lower.FragmentV1.S4Homes.R1
