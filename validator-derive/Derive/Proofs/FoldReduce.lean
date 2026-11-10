import Derive.Cert

namespace Derive.Proofs
variable {σ α M : Type}

theorem grouping_valid (C : MonoidCert σ α M) (step : σ → α → σ)
    (h : C.Obligations step) (g : Grouping α) (hn : g.leaves.length ≤ C.N) :
    C.valid (g.reduce C) g.leaves.length := by
  induction g with
  | empty => exact h.valid_e
  | leaf a => exact h.valid_h a
  | node l r ihl ihr =>
    simp only [Grouping.leaves, List.length_append] at hn ⊢
    exact h.valid_op _ _ _ _ hn (ihl (by omega)) (ihr (by omega))

/-- (a): validity and the length bound propagate through every grouping. -/
theorem lemma_a : foldReduceStatement := by
  intro σ α M C step h g
  induction g with
  | empty => intro s hn; exact (h.act_e s).symm
  | leaf a => intro s hn; exact (h.act_h s a).symm
  | node l r ihl ihr =>
    intro s hn
    simp only [Grouping.leaves, List.length_append] at hn
    have hl : l.leaves.length ≤ C.N := by omega
    have hr : r.leaves.length ≤ C.N := by omega
    simp only [Grouping.leaves, Grouping.reduce, List.foldl_append]
    rw [ihl s hl, ihr _ hr]
    exact (h.act_op _ _ _ _ _ hn (grouping_valid C step h l hl) (grouping_valid C step h r hr)).symm

end Derive.Proofs
