import Derive.Cert

namespace Derive.Proofs
variable {σ α : Type}

theorem window_fold (W : WindowCert σ α) (init : σ) (step : σ → α → σ)
    (h : W.Obligations init step) (xs w : List α) (hw : w.length = W.k) :
    xs.foldl step (W.stateOf w) = W.stateOf ((w ++ xs).drop xs.length) := by
  induction xs generalizing w with
  | nil => simp
  | cons a xs ih =>
    rw [List.foldl_cons, ← h.shift w a hw]
    have hw' : ((w ++ [a]).drop 1).length = W.k := by simp [hw]
    rw [ih _ hw']
    have hcat : (w ++ [a]).drop 1 ++ xs = (w ++ a :: xs).drop 1 := by
      have hh : w ++ a :: xs = (w ++ [a]) ++ xs := by simp
      rw [hh]
      exact (List.drop_append_of_le_length (l₁ := w ++ [a]) (l₂ := xs) (i := 1) (by simp)).symm
    rw [hcat, List.drop_drop]
    simp [Nat.add_comm]

/-- (d): a bounded window represents every exclusive prefix, including k=0. -/
theorem lemma_d : windowStatement := by
  intro σ α W init step h xs i hi
  have hf := window_fold W init step h (xs.take i) (List.replicate W.k W.pad) (by simp)
  simpa [h.pad_init, List.length_take, Nat.min_eq_left hi] using hf

end Derive.Proofs
