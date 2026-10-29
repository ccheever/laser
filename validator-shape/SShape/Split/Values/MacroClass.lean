import SShape.Split.Values.MacroInfo

-- @ref LLP 0002.003#34-producers — connect the finite path classes to the full-width arithmetic predicates.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem initial_class (band : Nat) (bound : band < 9) (x : Addr) (guard : Guard x band) :
    initialPredicate x = classBool 0 band := by
  apply Bool.eq_iff_iff.mpr
  rw [initial_nat]
  match band with
  | 0 =>
    have bounds := guard
    change 0 ≤ x.toNat ∧ x.toNat < 48 at bounds
    change initialNat x.toNat ↔ ((false : Bool) = true)
    simp [initialNat]
    omega
  | 1 =>
    have bounds := guard
    change 48 ≤ x.toNat ∧ x.toNat < 58 at bounds
    change initialNat x.toNat ↔ ((false : Bool) = true)
    simp [initialNat]
    omega
  | 2 =>
    have bounds := guard
    change 58 ≤ x.toNat ∧ x.toNat < 65 at bounds
    change initialNat x.toNat ↔ ((false : Bool) = true)
    simp [initialNat]
    omega
  | 3 =>
    have bounds := guard
    change 65 ≤ x.toNat ∧ x.toNat < 91 at bounds
    change initialNat x.toNat ↔ ((true : Bool) = true)
    simp [initialNat]
    omega
  | 4 =>
    have bounds := guard
    change 91 ≤ x.toNat ∧ x.toNat < 95 at bounds
    change initialNat x.toNat ↔ ((false : Bool) = true)
    simp [initialNat]
    omega
  | 5 =>
    have bounds := guard
    change 95 ≤ x.toNat ∧ x.toNat < 96 at bounds
    change initialNat x.toNat ↔ ((true : Bool) = true)
    simp [initialNat]
    omega
  | 6 =>
    have bounds := guard
    change 96 ≤ x.toNat ∧ x.toNat < 97 at bounds
    change initialNat x.toNat ↔ ((false : Bool) = true)
    simp [initialNat]
    omega
  | 7 =>
    have bounds := guard
    change 97 ≤ x.toNat ∧ x.toNat < 123 at bounds
    change initialNat x.toNat ↔ ((true : Bool) = true)
    simp [initialNat]
    omega
  | 8 =>
    have bounds := guard
    change 123 ≤ x.toNat ∧ x.toNat < 18446744073709551616 at bounds
    change initialNat x.toNat ↔ ((false : Bool) = true)
    simp [initialNat]
    omega
  | b+9 => omega

theorem word_class (band : Nat) (bound : band < 9) (x : Addr) (guard : Guard x band) :
    wordPredicate x = classBool 1 band := by
  apply Bool.eq_iff_iff.mpr
  rw [word_nat]
  match band with
  | 0 =>
    have bounds := guard
    change 0 ≤ x.toNat ∧ x.toNat < 48 at bounds
    change wordNat x.toNat ↔ ((false : Bool) = true)
    simp [wordNat,initialNat]
    omega
  | 1 =>
    have bounds := guard
    change 48 ≤ x.toNat ∧ x.toNat < 58 at bounds
    change wordNat x.toNat ↔ ((true : Bool) = true)
    simp [wordNat,initialNat]
    omega
  | 2 =>
    have bounds := guard
    change 58 ≤ x.toNat ∧ x.toNat < 65 at bounds
    change wordNat x.toNat ↔ ((false : Bool) = true)
    simp [wordNat,initialNat]
    omega
  | 3 =>
    have bounds := guard
    change 65 ≤ x.toNat ∧ x.toNat < 91 at bounds
    change wordNat x.toNat ↔ ((true : Bool) = true)
    simp [wordNat,initialNat]
    omega
  | 4 =>
    have bounds := guard
    change 91 ≤ x.toNat ∧ x.toNat < 95 at bounds
    change wordNat x.toNat ↔ ((false : Bool) = true)
    simp [wordNat,initialNat]
    omega
  | 5 =>
    have bounds := guard
    change 95 ≤ x.toNat ∧ x.toNat < 96 at bounds
    change wordNat x.toNat ↔ ((true : Bool) = true)
    simp [wordNat,initialNat]
    omega
  | 6 =>
    have bounds := guard
    change 96 ≤ x.toNat ∧ x.toNat < 97 at bounds
    change wordNat x.toNat ↔ ((false : Bool) = true)
    simp [wordNat,initialNat]
    omega
  | 7 =>
    have bounds := guard
    change 97 ≤ x.toNat ∧ x.toNat < 123 at bounds
    change wordNat x.toNat ↔ ((true : Bool) = true)
    simp [wordNat,initialNat]
    omega
  | 8 =>
    have bounds := guard
    change 123 ≤ x.toNat ∧ x.toNat < 18446744073709551616 at bounds
    change wordNat x.toNat ↔ ((false : Bool) = true)
    simp [wordNat,initialNat]
    omega
  | b+9 => omega

theorem predicate_class (number band : Nat) (bound : band < 9) (x : Addr) (guard : Guard x band) :
    macroPredicate number x = classBool number band := by
  by_cases initial : number = 0
  · subst number
    exact initial_class band bound x guard
  · have words := word_class band bound x guard
    simpa only [macroPredicate,classBool,initial,↓reduceIte,show ¬(1 : Nat) = 0 by decide] using words

end SShape.Split.Values
