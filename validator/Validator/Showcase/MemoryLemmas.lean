import Validator.Showcase.LaneLemmas

/-!
[inferred] Reusable memory frame lemma; no modification of Validator.Core.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — equality of byte-addressed memory.
-/
namespace Validator.Showcase

theorem writeLE_frame (m : Mem) (a x : Addr) (n : Nat) (v : BitVec (8*n))
    (outside : ∀ i, i < n → x ≠ a + BitVec.ofNat 64 i) :
    (m.writeLE a n v) x = m x := by
  induction n generalizing m a with
  | zero => rfl
  | succ n ih =>
    rw [Mem.writeLE]
    rw [ih]
    · have h0 : x ≠ a := by simpa using outside 0 (by omega)
      simp [h0]
    · intro i hi
      simpa [Nat.add_comm i 1, BitVec.ofNat_add, BitVec.add_assoc] using outside (i+1) (by omega)

end Validator.Showcase
