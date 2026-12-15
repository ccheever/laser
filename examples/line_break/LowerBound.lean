import Std

/- @ref LLP 0038#returning-to-paragraph-bytes — detached search model. The caller supplies a nondecreasing sequence
of extracted high halves. Indices are natural numbers. The bounds below also
justify using u32 addition and subtraction modulo 2^32 on this path. -/
namespace Projection

def Lower (key : Nat → Nat) (n byte result : Nat) : Prop :=
  result ≤ n ∧ (∀ i, i < result → key i < byte) ∧
    (∀ i, result ≤ i → i < n → byte ≤ key i)

def finish (key : Nat → Nat) (n byte base : Nat) : Nat :=
  if base ≥ n then n else if key base < byte then base + 1 else base

def seek (key : Nat → Nat) (n byte : Nat) : Nat → Nat → Nat → Nat
  | 0, b, _ => finish key n byte b
  | fuel + 1, b, w =>
    if w ≤ 1 then finish key n byte b else
    let half := w / 2
    let mid := b + half
    if mid ≥ n then n else
    seek key n byte fuel (if key mid < byte then mid else b) (w - half)

theorem finish_ok (key : Nat → Nat) (n byte b w : Nat)
    (width : w ≤ 1) (fits : b+w ≤ n)
    (left : ∀ i, i < b → key i < byte)
    (right : ∀ i, b+w ≤ i → i < n → byte ≤ key i) :
    Lower key n byte (finish key n byte b) := by
  unfold finish
  split
  · exact ⟨by omega, fun i h => left i (by omega), fun i a c => by omega⟩
  split
  · refine ⟨by omega, ?_, fun i a c => right i (by omega) c⟩
    intro i h
    by_cases e : i = b
    · subst i; assumption
    exact left i (by omega)
  · refine ⟨by omega, left, ?_⟩
    intro i a c
    by_cases e : i = b
    · subst i; omega
    exact right i (by omega) c

theorem seek_ok (key : Nat → Nat) (n byte : Nat)
    (sorted : ∀ i j, i ≤ j → j < n → key i ≤ key j)
    (size : n < 2^32)
    (fuel b w : Nat) (width : w ≤ 2^fuel) (fits : b+w ≤ n)
    (left : ∀ i, i < b → key i < byte)
    (right : ∀ i, b+w ≤ i → i < n → byte ≤ key i) :
    Lower key n byte (seek key n byte fuel b w) := by
  induction fuel generalizing b w with
  | zero =>
    simp only [Nat.pow_zero] at width
    exact finish_ok key n byte b w width fits left right
  | succ fuel ih =>
    rw [seek]
    split
    · exact finish_ok key n byte b w (by omega) fits left right
    simp only [Nat.pow_succ] at width
    have valid : b+w/2 < n := by omega
    have no_wrap : b+w/2 < 2^32 ∧ w/2 ≤ w := by omega
    rw [ite_eq_right (Nat.not_le.mpr valid)]
    split
    · apply ih _ _ (by omega) (by omega)
      · intro i h
        exact Nat.lt_of_le_of_lt (sorted i (b+w/2) (by omega) valid) (by assumption)
      · intro i h c
        exact right i (by omega) c
    · apply ih _ _ (by omega) (by omega) left
      intro i h c
      exact Nat.le_trans (by omega : byte ≤ key (b+w/2)) (sorted _ _ (by omega) c)

theorem partition_point (key : Nat → Nat) (n byte : Nat)
    (sorted : ∀ i j, i ≤ j → j < n → key i ≤ key j) (size : n < 2^32) :
    Lower key n byte (seek key n byte 32 0 n) :=
  seek_ok key n byte sorted size 32 0 n (by omega) (by omega)
    (fun i h => by omega) (fun i h c => by omega)

-- A shortened loop bound silently loses the element at byte two.
example : seek id 131073 2 16 0 131073 ≠ 2 := by decide
example : seek id 131073 2 32 0 131073 = 2 := by decide

#print axioms partition_point
end Projection
