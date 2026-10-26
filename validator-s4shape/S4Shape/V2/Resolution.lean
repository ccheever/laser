import S4Shape.V2.Resolved.F17

-- @ref LLP 0002.003#34-producers — assemble resolution without repeating label-map construction.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeResolvedData : Resolved :=
  ⟨shapeResolvedInstructions00 ++ (shapeResolvedInstructions01 ++ (shapeResolvedInstructions02 ++ (shapeResolvedInstructions03 ++ (shapeResolvedInstructions04 ++ (shapeResolvedInstructions05 ++ (shapeResolvedInstructions06 ++ (shapeResolvedInstructions07 ++ (shapeResolvedInstructions08 ++ (shapeResolvedInstructions09 ++ (shapeResolvedInstructions10 ++ (shapeResolvedInstructions11 ++ (shapeResolvedInstructions12 ++ (shapeResolvedInstructions13 ++ (shapeResolvedInstructions14 ++ (shapeResolvedInstructions15 ++ (shapeResolvedInstructions16 ++ (shapeResolvedInstructions17 ++ ([])))))))))))))))))),
  shapeResolvedNodes00 ++ (shapeResolvedNodes01 ++ (shapeResolvedNodes02 ++ (shapeResolvedNodes03 ++ (shapeResolvedNodes04 ++ (shapeResolvedNodes05 ++ (shapeResolvedNodes06 ++ (shapeResolvedNodes07 ++ (shapeResolvedNodes08 ++ (shapeResolvedNodes09 ++ (shapeResolvedNodes10 ++ (shapeResolvedNodes11 ++ (shapeResolvedNodes12 ++ (shapeResolvedNodes13 ++ (shapeResolvedNodes14 ++ (shapeResolvedNodes15 ++ (shapeResolvedNodes16 ++ (shapeResolvedNodes17 ++ ([])))))))))))))))))),
  shapeResolvedCalls00 ++ (shapeResolvedCalls01 ++ (shapeResolvedCalls02 ++ (shapeResolvedCalls03 ++ (shapeResolvedCalls04 ++ (shapeResolvedCalls05 ++ (shapeResolvedCalls06 ++ (shapeResolvedCalls07 ++ (shapeResolvedCalls08 ++ (shapeResolvedCalls09 ++ (shapeResolvedCalls10 ++ (shapeResolvedCalls11 ++ (shapeResolvedCalls12 ++ (shapeResolvedCalls13 ++ (shapeResolvedCalls14 ++ (shapeResolvedCalls15 ++ (shapeResolvedCalls16 ++ (shapeResolvedCalls17 ++ ([]))))))))))))))))))⟩

theorem shape_resolved_instructions :
    resolveItems shapeLabels17.1 shapeAllLabels.1 shapeSymbolic.items 0 =
      .ok shapeResolvedData.instructions := by
  unfold shapeSymbolic
  simp only [appendFunction]
  rewrite [resolveItems_append_ok shapeResolvedInstructions00_eq, shapeByteStep00,
    resolveItems_append_ok shapeResolvedInstructions01_eq, shapeByteStep01,
    resolveItems_append_ok shapeResolvedInstructions02_eq, shapeByteStep02,
    resolveItems_append_ok shapeResolvedInstructions03_eq, shapeByteStep03,
    resolveItems_append_ok shapeResolvedInstructions04_eq, shapeByteStep04,
    resolveItems_append_ok shapeResolvedInstructions05_eq, shapeByteStep05,
    resolveItems_append_ok shapeResolvedInstructions06_eq, shapeByteStep06,
    resolveItems_append_ok shapeResolvedInstructions07_eq, shapeByteStep07,
    resolveItems_append_ok shapeResolvedInstructions08_eq, shapeByteStep08,
    resolveItems_append_ok shapeResolvedInstructions09_eq, shapeByteStep09,
    resolveItems_append_ok shapeResolvedInstructions10_eq, shapeByteStep10,
    resolveItems_append_ok shapeResolvedInstructions11_eq, shapeByteStep11,
    resolveItems_append_ok shapeResolvedInstructions12_eq, shapeByteStep12,
    resolveItems_append_ok shapeResolvedInstructions13_eq, shapeByteStep13,
    resolveItems_append_ok shapeResolvedInstructions14_eq, shapeByteStep14,
    resolveItems_append_ok shapeResolvedInstructions15_eq, shapeByteStep15,
    resolveItems_append_ok shapeResolvedInstructions16_eq, shapeByteStep16,
    resolveItems_append_ok shapeResolvedInstructions17_eq, shapeByteStep17]
  rfl

theorem shape_resolved_nodes : shapeSymbolic.nodes.mapM (resolveNode shapeLabels17.1) =
    .ok shapeResolvedData.nodes := by
  unfold shapeSymbolic
  simp only [appendFunction]
  rewrite [mapM_append_ok shapeResolvedNodes00_eq,
    mapM_append_ok shapeResolvedNodes01_eq,
    mapM_append_ok shapeResolvedNodes02_eq,
    mapM_append_ok shapeResolvedNodes03_eq,
    mapM_append_ok shapeResolvedNodes04_eq,
    mapM_append_ok shapeResolvedNodes05_eq,
    mapM_append_ok shapeResolvedNodes06_eq,
    mapM_append_ok shapeResolvedNodes07_eq,
    mapM_append_ok shapeResolvedNodes08_eq,
    mapM_append_ok shapeResolvedNodes09_eq,
    mapM_append_ok shapeResolvedNodes10_eq,
    mapM_append_ok shapeResolvedNodes11_eq,
    mapM_append_ok shapeResolvedNodes12_eq,
    mapM_append_ok shapeResolvedNodes13_eq,
    mapM_append_ok shapeResolvedNodes14_eq,
    mapM_append_ok shapeResolvedNodes15_eq,
    mapM_append_ok shapeResolvedNodes16_eq,
    mapM_append_ok shapeResolvedNodes17_eq]
  rfl

theorem shape_resolved_calls : shapeSymbolic.calls.mapM (resolveCall shapeLabels17.1) =
    .ok shapeResolvedData.calls := by
  unfold shapeSymbolic
  simp only [appendFunction]
  rewrite [mapM_append_ok shapeResolvedCalls00_eq,
    mapM_append_ok shapeResolvedCalls01_eq,
    mapM_append_ok shapeResolvedCalls02_eq,
    mapM_append_ok shapeResolvedCalls03_eq,
    mapM_append_ok shapeResolvedCalls04_eq,
    mapM_append_ok shapeResolvedCalls05_eq,
    mapM_append_ok shapeResolvedCalls06_eq,
    mapM_append_ok shapeResolvedCalls07_eq,
    mapM_append_ok shapeResolvedCalls08_eq,
    mapM_append_ok shapeResolvedCalls09_eq,
    mapM_append_ok shapeResolvedCalls10_eq,
    mapM_append_ok shapeResolvedCalls11_eq,
    mapM_append_ok shapeResolvedCalls12_eq,
    mapM_append_ok shapeResolvedCalls13_eq,
    mapM_append_ok shapeResolvedCalls14_eq,
    mapM_append_ok shapeResolvedCalls15_eq,
    mapM_append_ok shapeResolvedCalls16_eq,
    mapM_append_ok shapeResolvedCalls17_eq]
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

theorem shape_resolved : resolveSymbolic compilationProgram shapeSymbolic = .ok shapeResolvedData :=
  resolveSymbolic_of_parts compilationProgram shapeSymbolic shapeLabels17 compilationPools shapeAllLabels.1
    shapeResolvedData shape_labels compilation_pools shape_allLabels shape_resolved_instructions
    shape_resolved_nodes shape_resolved_calls

#print axioms shape_resolved
end S4Shape.V2
