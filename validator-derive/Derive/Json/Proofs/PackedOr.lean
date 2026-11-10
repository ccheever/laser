import Derive.Proofs.PackedOr
import Derive.Json.Proofs.Needs

namespace Derive.Json.Proofs

/-- Reconcile the list-and-mask interface with library (k)'s packed vector. -/
theorem packedOr_of_library : packedOrStatement := by
  intro α xs flag enter m hlen hbits
  let blk : Vector α 64 := ⟨xs.toArray, by simpa using hlen⟩
  have hlist : blk.toList = xs := by simp [blk]
  have hmask : Derive.Bulk.pack flag blk = m := by
    apply BitVec.eq_of_getLsbD_eq
    intro i hi
    rw [Derive.Proofs.lemma_f α flag blk i hi, hbits i hi]
    congr 1
  have hk := Derive.Proofs.lemma_k α flag blk enter
  rw [hlist, hmask, Bool.or_comm] at hk
  exact hk

end Derive.Json.Proofs
