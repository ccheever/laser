import S4Shape.V2.Labelled.F17

-- @ref LLP 0002.003#34-producers — compose cached label maps before resolving each function.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem gatherLabels_append_ok {head : List Encode.Item} {pc : Nat} {labels : Labels}
    {next : Labels × Nat} (h : gatherLabels head pc labels = .ok next) (tail : List Encode.Item) :
    gatherLabels (head ++ tail) pc labels = gatherLabels tail next.2 next.1 := by
  rewrite [gatherLabels_append, h]
  rfl

theorem shape_labels : gatherLabels shapeSymbolic.items 0 {} = .ok shapeLabels17 := by
  unfold shapeSymbolic
  simp only [appendFunction]
  rewrite [gatherLabels_append_ok shapeLabels00_eq,
    gatherLabels_append_ok shapeLabels01_eq,
    gatherLabels_append_ok shapeLabels02_eq,
    gatherLabels_append_ok shapeLabels03_eq,
    gatherLabels_append_ok shapeLabels04_eq,
    gatherLabels_append_ok shapeLabels05_eq,
    gatherLabels_append_ok shapeLabels06_eq,
    gatherLabels_append_ok shapeLabels07_eq,
    gatherLabels_append_ok shapeLabels08_eq,
    gatherLabels_append_ok shapeLabels09_eq,
    gatherLabels_append_ok shapeLabels10_eq,
    gatherLabels_append_ok shapeLabels11_eq,
    gatherLabels_append_ok shapeLabels12_eq,
    gatherLabels_append_ok shapeLabels13_eq,
    gatherLabels_append_ok shapeLabels14_eq,
    gatherLabels_append_ok shapeLabels15_eq,
    gatherLabels_append_ok shapeLabels16_eq,
    gatherLabels_append_ok shapeLabels17_eq]
  rfl

def compilationPools : Encode.Pools := ⟨[⟨"$threshold", 55000, 309⟩],
  compilationProgram.constants.flatMap (·.bytes)⟩

theorem compilation_pools : Encode.placePools compilationProgram.constants shapeLabels17.2 = .ok compilationPools := by
  snapshot_rfl

def shapeAllLabels : Labels × Nat := labels% (do
  let all ← withPools shapeLabels17.1 compilationPools.offsets
  return (all, shapeLabels17.2))

theorem shape_allLabels : withPools shapeLabels17.1 compilationPools.offsets = .ok shapeAllLabels.1 := by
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

#print axioms shape_labels
end S4Shape.V2
