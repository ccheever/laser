import Derive.Cert

namespace Derive.Proofs

/-- (c): both the emitted stream and the final states compose. -/
theorem lemma_c : composeStatement := by
  intro σ τ α β γ A B s t xs
  induction xs generalizing s t with
  | nil => exact ⟨rfl, rfl⟩
  | cons a xs ih =>
    obtain ⟨ho, hs⟩ := ih (A.step s a) (B.step t (A.out s a))
    exact ⟨congrArg (B.out t (A.out s a) :: ·) ho, hs⟩

end Derive.Proofs
