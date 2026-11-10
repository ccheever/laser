import Derive.Cert

namespace Derive.Proofs

/-- (i): a step homomorphism is a fold homomorphism. -/
theorem lemma_i : simulationStatement := by
  intro σ τ α f step step' h s xs
  induction xs generalizing s with
  | nil => rfl
  | cons a xs ih => simpa [h] using ih (step s a)

end Derive.Proofs
