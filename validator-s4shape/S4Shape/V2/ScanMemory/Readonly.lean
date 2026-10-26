import S4Shape.V2.ScanMemory.Assembly

-- @ref LLP 0002.003#118-s4-the-route — expose only the five literal formals still needing scalar protection.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def VariantReadonlyAt (name : Name) : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre
    (fun af av c d _ => ∀ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
      runs.variantExit.frame.read runs.variantExit.state name = d.frame.read d.state name)

structure ReadonlyRows : Prop where
  finish : VariantReadonlyAt "end@1289"
  start : VariantReadonlyAt "start@1300"
  refusals : VariantReadonlyAt "s@1319.nref"
  line : VariantReadonlyAt "s@1319.line"
  base : VariantReadonlyAt "s@1319.base"

theorem protected_formals (formal : name ∈ shapeScan.params.flatMap paramNames)
    (readonly : name ∉ scanMutable) :
    name ∈ ["end@1289","start@1300","s@1319.nref","s@1319.line","s@1319.base"] := by
  have params : shapeScan.params.flatMap paramNames =
      ["end@1289","start@1300","s@1319.ntok","s@1319.nref","s@1319.depth","s@1319.line",
        "s@1319.base","s@1319.seen","s@1319.first","s@1319.second","bad_col@1360"] := rfl
  rw [params] at formal
  simp only [List.mem_cons,List.mem_nil_iff,or_false] at formal
  rcases formal with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals simp_all [scanMutable]

theorem readonly_of_rows (rows : ReadonlyRows) : VariantReadonly := by
  intro af av c d pre entries same contract pools runs name formal readonly
  have choices := protected_formals formal readonly
  simp only [List.mem_cons,List.mem_nil_iff,or_false] at choices
  rcases choices with rfl | rfl | rfl | rfl | rfl
  · exact rows.finish af av c d pre entries same contract pools runs
  · exact rows.start af av c d pre entries same contract pools runs
  · exact rows.refusals af av c d pre entries same contract pools runs
  · exact rows.line af av c d pre entries same contract pools runs
  · exact rows.base af av c d pre entries same contract pools runs

#print axioms readonly_of_rows
end S4Shape.V2.ScanMemory
