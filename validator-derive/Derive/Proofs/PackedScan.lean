import Derive.Cert

namespace Derive.Proofs

/-- (e): adjacent consistency determines every represented exclusive prefix. -/
theorem lemma_e : packedScanStatement := by
  intro α W step xs c S h i hi
  induction i with
  | zero => exact h.1 hi
  | succ i ih =>
    rw [h.2 i hi, ih (by omega)]
    simp [List.range_succ, List.map_append, List.foldl_append]

end Derive.Proofs
