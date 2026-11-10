import Derive.CertK
import Derive.Proofs.Packing

namespace Derive.Proofs

theorem fold_or_any {α : Type} (f : α → Bool) (xs : List α) (entering : Bool) :
    xs.foldl (fun flag a => flag || f a) entering = (entering || xs.any f) := by
  induction xs generalizing entering with
  | nil => simp
  | cons a xs ih => simpa [Bool.or_assoc] using ih (entering || f a)

theorem pack_zero_iff {α : Type} (f : α → Bool) (blk : Vector α 64) :
    Bulk.pack f blk = 0 ↔ blk.toList.any f = false := by
  rw [List.any_eq_false]
  constructor
  · intro h a ha
    obtain ⟨i, hi, hia⟩ := List.mem_iff_getElem.mp ha
    have hi64 : i < 64 := by simpa using hi
    have hf := lemma_f α f blk i hi64
    rw [h] at hf
    have ha' : blk[i] = a := (Vector.getElem_toList hi).symm.trans hia
    rw [ha'] at hf
    simpa using hf.symm
  · intro h
    apply BitVec.eq_of_getLsbD_eq
    intro i hi
    rw [lemma_f α f blk i hi]
    have hf := h blk[i] (by rw [← Vector.getElem_toList (by simpa using hi)]; exact List.getElem_mem _)
    simpa using hf

/-- (k): a packed nonzero test is the OR fold, including its entering flag. -/
theorem lemma_k : packedOrStatement := by
  intro α f blk entering
  rw [fold_or_any]
  have hz := pack_zero_iff f blk
  have hb : (Bulk.pack f blk != 0) = blk.toList.any f := by
    cases ha : blk.toList.any f <;> simp_all
  rw [hb, Bool.or_comm]

end Derive.Proofs
