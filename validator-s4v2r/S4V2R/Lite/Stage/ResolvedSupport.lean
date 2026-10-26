import S4Homes.R1.ResolvedSupport
import S4V2R.Lite.Stage.Labelled.F17

-- @ref LLP 0002.003#34-producers — compose cached label maps before resolving each function.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

export _root_.Validator.Lower.FragmentV1.S4Homes.R1 (gatherLabels_append_ok)

theorem lexer_labels : gatherLabels lexerSymbolic.items 0 {} = .ok lexerLabels17 := by
  unfold lexerSymbolic
  simp only [S4Homes.appendFunction]
  rewrite [gatherLabels_append_ok lexerLabels00_eq,
    gatherLabels_append_ok lexerLabels01_eq,
    gatherLabels_append_ok lexerLabels02_eq,
    gatherLabels_append_ok lexerLabels03_eq,
    gatherLabels_append_ok lexerLabels04_eq,
    gatherLabels_append_ok lexerLabels05_eq,
    gatherLabels_append_ok lexerLabels06_eq,
    gatherLabels_append_ok lexerLabels07_eq,
    gatherLabels_append_ok lexerLabels08_eq,
    gatherLabels_append_ok lexerLabels09_eq,
    gatherLabels_append_ok lexerLabels10_eq,
    gatherLabels_append_ok lexerLabels11_eq,
    gatherLabels_append_ok lexerLabels12_eq,
    gatherLabels_append_ok lexerLabels13_eq,
    gatherLabels_append_ok lexerLabels14_eq,
    gatherLabels_append_ok lexerLabels15_eq,
    gatherLabels_append_ok lexerLabels16_eq,
    gatherLabels_append_ok lexerLabels17_eq]
  rfl

def lexerPools : Encode.Pools := ⟨[⟨"$threshold", 38580, 309⟩],
  program.constants.flatMap (·.bytes)⟩

theorem lexer_pools : Encode.placePools program.constants lexerLabels17.2 = .ok lexerPools := by
  snapshot_rfl

def lexerAllLabels : Labels × Nat := labels% (do
  let all ← withPools lexerLabels17.1 lexerPools.offsets
  return (all, lexerLabels17.2))

theorem lexer_allLabels : withPools lexerLabels17.1 lexerPools.offsets = .ok lexerAllLabels.1 := by
  snapshot_rfl

export _root_.Validator.Lower.FragmentV1.S4Homes.R1 (resolveItems_append_ok)

export _root_.Validator.Lower.FragmentV1.S4Homes.R1 (mapM_append_ok)

#print axioms lexer_labels
end S4V2R.Lite.Stage
