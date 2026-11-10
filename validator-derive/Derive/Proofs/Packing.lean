import Derive.Cert

namespace Derive.Proofs

theorem singleton_bit (j : Fin 64) (i : Nat) (hi : i < 64) :
    (1#64 <<< j.val).getLsbD i = decide (j.val = i) := by
  simp only [BitVec.getLsbD_shiftLeft, BitVec.getLsbD_one]
  apply Bool.eq_iff_iff.mpr
  simp
  omega

theorem pack_fold_bit {α : Type} (f : α → Bool) (blk : Vector α 64)
    (i : Nat) (hi : i < 64) (xs : List (Fin 64)) (acc : Bulk.Mask) :
    (xs.foldl (fun m j => if f blk[j] then m ||| (1#64 <<< j.val) else m) acc).getLsbD i =
      (acc.getLsbD i || xs.any (fun j => f blk[j] && decide (j.val = i))) := by
  induction xs generalizing acc with
  | nil => simp
  | cons j xs ih =>
    rw [List.foldl_cons, ih]
    cases hf : f blk[j.val] <;>
      simp [hf, BitVec.getLsbD_or, singleton_bit j i hi, Bool.or_assoc]

/-- (f): each packed bit is its lane's predicate. -/
theorem lemma_f : packStatement := by
  intro α f blk i hi
  rw [Bulk.pack, pack_fold_bit f blk i hi]
  change ((0#64).getLsbD i || (List.finRange 64).any (fun j => f blk[j] && decide (j.val = i))) = f blk[i]
  rw [BitVec.getLsbD_zero (w := 64) (i := i), Bool.false_or]
  apply Bool.eq_iff_iff.mpr
  simp only [List.any_eq_true, Bool.and_eq_true, decide_eq_true_eq]
  constructor
  · rintro ⟨j, _, hf, hj⟩
    have : j = (⟨i, hi⟩ : Fin 64) := Fin.ext hj
    subst j
    exact hf
  · intro hf
    exact ⟨⟨i, hi⟩, List.mem_finRange _, hf, rfl⟩

end Derive.Proofs
