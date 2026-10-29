import SShape.Split.Safety.FactsSound
import SShape.Split.Safety.Normal

-- @ref LLP 0002.003#34-producers — identify the five permitted fusion entry points and check all ordinary exits remain at macro boundaries.
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem macro_array : Certificate.proposal.macros = #[
    ⟨3362,3376,12,0,17,3343,3350,"initial"⟩,
    ⟨3390,3413,4,0,17,3364,3375,"word"⟩,
    ⟨1844,1867,12,0,17,1837,1848,"word"⟩,
    ⟨3934,3967,4,7,17,3896,3907,"word"⟩] := by unfold Certificate.proposal; rfl

theorem boundary_normal (i : Nat) (boundary : Local.boundary i = true) (ordinary : Local.entry i = false) : Normal i := by
  have entries : i ∉ [76,3362,3390,1844,3934] := of_decide_eq_false ordinary
  simp only [List.mem_cons,List.not_mem_nil,or_false,not_or] at entries
  simp only [Local.boundary,Bool.and_eq_true,Bool.not_eq_true',decide_eq_false_iff_not] at boundary
  refine ⟨?_,by omega⟩
  unfold Certificate.macroAt
  apply Array.find?_eq_none.mpr
  intro m member
  rw [macro_array] at member
  simp only [List.mem_toArray,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl
  all_goals simp only [decide_eq_true_eq]; omega

theorem entry_cases (i : Nat) (entry : Local.entry i = true) :
    i = 76 ∨ i = 3362 ∨ i = 3390 ∨ i = 1844 ∨ i = 3934 := by
  simpa only [Local.entry,decide_eq_true_eq,List.mem_cons,List.not_mem_nil,or_false] using entry

end SShape.Split.Safety
