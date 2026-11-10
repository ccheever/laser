import Derive.Cert

namespace Derive.Proofs

/-- (j): saturation also covers callers whose valid count exceeds 64. -/
theorem lemma_j : validMaskStatement := by
  intro r i hi
  simp only [Bulk.validMask, BitVec.getLsbD_ushiftRight, BitVec.getLsbD_allOnes]
  apply Bool.eq_iff_iff.mpr
  simp only [decide_eq_true_eq]
  omega

end Derive.Proofs
