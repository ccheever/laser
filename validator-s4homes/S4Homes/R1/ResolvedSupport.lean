import S4Homes.R1.Labelled.F17

-- @ref LLP 0002.003#34-producers — compose cached label maps before resolving each function.
namespace Validator.Lower.FragmentV1.S4Homes.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem gatherLabels_append_ok {head : List Encode.Item} {pc : Nat} {labels : Labels}
    {next : Labels × Nat} (h : gatherLabels head pc labels = .ok next) (tail : List Encode.Item) :
    gatherLabels (head ++ tail) pc labels = gatherLabels tail next.2 next.1 := by
  rewrite [gatherLabels_append, h]
  rfl

theorem lexer_labels : gatherLabels lexerSymbolic.items 0 {} = .ok lexerLabels17 := by
  unfold lexerSymbolic
  simp only [appendFunction]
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

def lexerPools : Encode.Pools := ⟨[⟨"$threshold", 45856, 309⟩],
  lexerS3.constants.flatMap (·.bytes)⟩

theorem lexer_pools : Encode.placePools lexerS3.constants lexerLabels17.2 = .ok lexerPools := by
  snapshot_rfl

def lexerAllLabels : Labels × Nat := labels% (do
  let all ← withPools lexerLabels17.1 lexerPools.offsets
  return (all, lexerLabels17.2))

theorem lexer_allLabels : withPools lexerLabels17.1 lexerPools.offsets = .ok lexerAllLabels.1 := by
  snapshot_rfl

theorem resolveItems_append_ok {code all : Labels} {head : List Encode.Item} {pc : Nat}
    {instructions : List Arm64.Instr} (h : resolveItems code all head pc = .ok instructions)
    (tail : List Encode.Item) :
    resolveItems code all (head ++ tail) pc = (do
      let rest ← resolveItems code all tail (pc + itemBytes head)
      return instructions ++ rest) := by
  rewrite [resolveItems_append, h]
  rfl

theorem mapM_append_ok {α β : Type} {f : α → LowerM β} {head : List α} {values : List β}
    (h : head.mapM f = .ok values) (tail : List α) :
    (head ++ tail).mapM f = (do
      let rest ← tail.mapM f
      return values ++ rest) := by
  rewrite [List.mapM_append, h]
  rfl

#print axioms lexer_labels
end Validator.Lower.FragmentV1.S4Homes.R1
