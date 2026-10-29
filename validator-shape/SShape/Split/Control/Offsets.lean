import SShape.Split.Control.MacroPaths

-- @ref LLP 0002.003#34-producers — bound the proposed actual source paths inside their quoted regions.
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem initialPath_shape (value : Addr) : ∃ tail, initialPath value = 0::tail ∧
    ∀ offset ∈ tail, 0 < offset ∧ offset < 14 := by
  refine ⟨(initialPath value).tail,rfl,?_⟩
  have checked : ((initialPath value).tail).all (fun offset => decide (0 < offset ∧ offset < 14)) = true := by
    unfold initialPath
    repeat' split
    all_goals decide +kernel
  intro offset member
  exact of_decide_eq_true (List.all_eq_true.mp checked offset member)

 theorem wordPath_shape (value : Addr) : ∃ tail, wordPath value = 0::tail ∧
    ∀ offset ∈ tail, 0 < offset ∧ offset < 23 := by
  refine ⟨(wordPath value).tail,rfl,?_⟩
  have checked : ((wordPath value).tail).all (fun offset => decide (0 < offset ∧ offset < 23)) = true := by
    unfold wordPath
    repeat' split
    all_goals decide +kernel
  intro offset member
  exact of_decide_eq_true (List.all_eq_true.mp checked offset member)

 theorem wideWordPath_shape (value : Addr) : ∃ tail, wideWordPath value = 0::tail ∧
    ∀ offset ∈ tail, 0 < offset ∧ offset < 33 := by
  refine ⟨(wideWordPath value).tail,rfl,?_⟩
  have checked : ((wideWordPath value).tail).all (fun offset => decide (0 < offset ∧ offset < 33)) = true := by
    unfold wideWordPath
    repeat' split
    all_goals decide +kernel
  intro offset member
  exact of_decide_eq_true (List.all_eq_true.mp checked offset member)

end SShape.Split.Control
