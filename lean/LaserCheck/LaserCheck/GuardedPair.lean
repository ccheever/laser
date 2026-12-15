-- @ref LLP 0034.008#trust-boundary — arithmetic on naturals only.
import Std

namespace Laser.GuardedPair

def total (start : Nat) (term : Nat → Nat) : Nat → Nat
  | 0 => start
  | k + 1 => total start term k + term k

theorem prefixBound (start : Nat) (term : Nat → Nat) (bounded : ∀ i, term i ≤ 2)
    (k : Nat) : total start term k ≤ start + 2 * k := by
  induction k with
  | zero => simp [total]
  | succ k ih =>
    rw [total]
    have := bounded k
    omega

def checked (a b : Nat) : Option Nat :=
  if a + b ≤ 4294967295 then some (a + b) else none

theorem step (start n k : Nat) (term : Nat → Nat) (bounded : ∀ i, term i ≤ 2)
    (guard : start + 2 * n ≤ 4294967295) (inRange : k < n) :
    checked (total start term k) (term k) = some (total start term (k + 1)) ∧
    (total start term k + term k) % 4294967296 = total start term (k + 1) := by
  have h := prefixBound start term bounded (k + 1)
  rw [total] at h ⊢
  have fits : total start term k + term k ≤ 4294967295 := by omega
  exact ⟨ite_eq_left fits, Nat.mod_eq_of_lt (by omega)⟩

theorem wide (start n : Nat) (s : start ≤ 4294967295) (t : n ≤ 4294967295) :
    start + 2 * n < 18446744073709551616 := by omega
end Laser.GuardedPair
#print axioms Laser.GuardedPair.prefixBound
#print axioms Laser.GuardedPair.step
#print axioms Laser.GuardedPair.wide
