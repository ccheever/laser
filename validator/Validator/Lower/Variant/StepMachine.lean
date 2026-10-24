import Validator.Lower.Variant.LayerExtra
import Validator.Lower.Variant.StepFetch
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] certify this image's SP/LR stability.
namespace Validator.Lower.Variant
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

theorem image_stable2 : Image.intended.all ExtraStable = true := by decide

theorem image_keeps (j : Fin Image.intended.length) (s : Arm64.State) :
    (Arm64.exec (Image.intended[j.val]) s).sp = s.sp ∧
    (Arm64.exec (Image.intended[j.val]) s).x 30 = s.x 30 := by
  apply extraStable_keeps
  exact List.all_eq_true.mp image_stable2 _ (List.getElem_mem _)

theorem path_keeps (base : Addr) (out : Region) (is : List Arm64.Instr) (s : Arm64.State)
    (h : FramedPath base out is s) :
    (execList is s).sp = s.sp ∧ (execList is s).x 30 = s.x 30 := by
  induction is generalizing s with
  | nil => exact ⟨rfl,rfl⟩
  | cons i is ih =>
    rcases h with ⟨⟨j,_,hi⟩,_,ht⟩
    have hk := image_keeps j s
    rw [hi] at hk
    obtain ⟨hs,hr⟩ := ih _ ht
    exact ⟨hs.trans hk.1,hr.trans hk.2⟩

#print axioms image_keeps
#print axioms path_keeps
end Validator.Lower.Variant
