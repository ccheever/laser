import SShape.Split.Rows

/-!
[inferred] These identities quantify over the complete 64-bit input, so the
macro adapter need not infer a byte bound from a wide result home.
-- @ref LLP 0002.003#34-producers — check wraparound and ORR against the actual word width.
-/
namespace SShape.Split.Values
open Validator
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def initialPredicate (x : BitVec 64) : Bool :=
  ((65 : BitVec 64).ule x && x.ule 90) ||
  ((97 : BitVec 64).ule x && x.ule 122) || (x == 95)

def wordPredicate (x : BitVec 64) : Bool :=
  initialPredicate x || ((48 : BitVec 64).ule x && x.ule 57)

def foldedInitial (x : BitVec 64) : Bool :=
  ((x ||| 32)-97).ule 25 || (x == 95)

def foldedWord (x : BitVec 64) : Bool :=
  ((x ||| 32)-97).ule 25 || (x-48).ule 9 || (x == 95)

private theorem fold_letters_byte : ∀ i : Fin 256,
    (((65 : BitVec 64).ule (BitVec.ofNat 64 i.val) && (BitVec.ofNat 64 i.val).ule 90) ||
      ((97 : BitVec 64).ule (BitVec.ofNat 64 i.val) && (BitVec.ofNat 64 i.val).ule 122)) =
      (((BitVec.ofNat 64 i.val) ||| 32)-97).ule 25 := by decide +kernel

theorem fold_letters (x : BitVec 64) :
    (((65 : BitVec 64).ule x && x.ule 90) ||
      ((97 : BitVec 64).ule x && x.ule 122)) = ((x ||| 32)-97).ule 25 := by
  by_cases small : x.toNat < 256
  · have result := fold_letters_byte ⟨x.toNat,small⟩
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using result
  · have growth : x.toNat ≤ (x ||| 32).toNat := by
      rw [BitVec.toNat_or]
      exact Nat.left_le_or
    have interval := ScalarLemmas.interval (x ||| 32) 97 122 (by decide)
    have difference : (122 : BitVec 64)-97 = 25 := rfl
    rw [difference] at interval
    rw [←interval]
    simp only [BitVec.ule_eq_decide,decide_eq_true_eq]
    have high : ¬x.toNat ≤ 90 := by omega
    have high' : ¬x.toNat ≤ 122 := by omega
    have foldedHigh : ¬(x ||| 32).toNat ≤ 122 := by omega
    simp only [show (90 : BitVec 64).toNat = 90 from rfl,
      show (122 : BitVec 64).toNat = 122 from rfl,
      decide_eq_false high,decide_eq_false high',decide_eq_false foldedHigh,
      Bool.and_false,Bool.false_or]

theorem initial_fold (x : BitVec 64) : initialPredicate x = foldedInitial x := by
  unfold initialPredicate foldedInitial
  rw [fold_letters]

theorem word_fold (x : BitVec 64) : wordPredicate x = foldedWord x := by
  unfold wordPredicate initialPredicate foldedWord
  rw [fold_letters]
  have interval := ScalarLemmas.interval x 48 57 (by decide)
  have difference : (57 : BitVec 64)-48 = 9 := rfl
  rw [difference] at interval
  rw [interval]
  cases ((x ||| 32)-97).ule 25 <;> cases (x == 95) <;> cases (x-48).ule 9 <;> rfl

#print axioms initial_fold
#print axioms word_fold
end SShape.Split.Values
