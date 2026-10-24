import Validator.Showcase.Spec

/-!
[inferred] Reusable byte-scan layer: the endpoint is bounded, all bytes before
it satisfy the predicate, and the endpoint fails when the sentinel does.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — padding and termination obligations.
-/
namespace Validator.Showcase

theorem scan_bounds (keep : Nat → Bool) (k p : Nat) :
    p ≤ Spec.scan keep k p ∧ Spec.scan keep k p ≤ p+k := by
  induction k generalizing p with
  | zero => simp [Spec.scan]
  | succ k ih =>
    simp only [Spec.scan]
    split
    · have := ih (p+1); omega
    · omega

theorem scan_before (keep : Nat → Bool) (k p : Nat) :
    ∀ j, p ≤ j → j < Spec.scan keep k p → keep j = true := by
  induction k generalizing p with
  | zero => intro j hj he; simp only [Spec.scan] at he; omega
  | succ k ih =>
    simp only [Spec.scan]
    split
    · rename_i hp
      intro j hj he
      by_cases h : j = p
      · simpa [h] using hp
      · exact ih (p+1) j (by omega) he
    · intro j hj he; omega

theorem scan_boundary (keep : Nat → Bool) (k p : Nat) (sentinel : keep (p+k) = false) :
    keep (Spec.scan keep k p) = false := by
  induction k generalizing p with
  | zero => simpa [Spec.scan] using sentinel
  | succ k ih =>
    simp only [Spec.scan]
    split
    · exact ih (p+1) (by simpa [Nat.add_assoc, Nat.add_comm, Nat.add_left_comm] using sentinel)
    · simpa using (show keep p ≠ true from ‹¬keep p = true›)
/-- [inferred] The next block advances min(16, distance to the endpoint). -/
theorem block_prefix (keep : Nat → Bool) (p e : Nat) (hpe : p ≤ e)
    (before : ∀ j, p ≤ j → j < e → keep j = true) (boundary : keep e = false) :
    (∀ j, j < min 16 (e-p) → keep (p+j) = true) ∧
    (min 16 (e-p) < 16 → keep (p+min 16 (e-p)) = false) := by
  constructor
  · intro j hj; apply before <;> omega
  · intro h
    have he : p+min 16 (e-p) = e := by omega
    simpa [he] using boundary
end Validator.Showcase
