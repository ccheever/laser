import Validator.Showcase.Utf8Layer

/-!
[inferred] Generic interpreter sequencing and address arithmetic laws.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — structured loop layer.
-/
namespace Validator.Showcase.Utf8Layer
open FragmentExt

set_option maxRecDepth 10000
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

theorem exec_block_append (f : Nat) (xs ys : List FragmentExt.Stmt) (s : State) :
    FragmentExt.exec f (FragmentExt.block (xs ++ ys)) s =
      (FragmentExt.exec f (FragmentExt.block xs) s).bind
        (FragmentExt.exec f (FragmentExt.block ys)) := by
  induction xs generalizing s with
  | nil => simp [FragmentExt.block,FragmentExt.exec]
  | cons x xs ih =>
    simp only [List.cons_append,FragmentExt.block,List.foldr_cons,FragmentExt.exec]
    simp only [FragmentExt.block] at ih
    cases hh : FragmentExt.exec f x s with
    | none => simp only [hh,Option.bind_none]
    | some t => simpa only [hh,Option.bind_some] using ih t

theorem low_mask (x : U64) : (x &&& 63).toNat = x.toNat % 64 := by
  rw [BitVec.toNat_and]
  exact Nat.and_two_pow_sub_one_eq_mod x.toNat 6

theorem high_mask (x : U64) :
    x &&& (18446744073709551552#64) = (x >>> 6) <<< 6 := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp only [BitVec.getLsbD_and, BitVec.getLsbD_shiftLeft, BitVec.getLsbD_ushiftRight]
  have hm : (18446744073709551552#64).getLsbD i = decide (6 ≤ i) := by
    have hh : (18446744073709551552#64) = ~~~(63#64) := by decide
    rw [hh, BitVec.getLsbD_not]
    have hl : (63#64).getLsbD i = decide (i < 6) := by
      change (BitVec.ofNat 64 (2^6-1)).getLsbD i = _
      change ((2^6-1)%2^64).testBit i = _
      rw [Nat.mod_eq_of_lt (by decide), Nat.testBit_two_pow_sub_one]
    simp only [hi, decide_true, Bool.true_and, hl, ← decide_not, Nat.not_lt]
  rw [hm]
  by_cases h : i < 6
  · simp [h,show ¬6 ≤ i by omega]
  · simp [h,hi,show 6 ≤ i by omega, show 6+(i-6)=i by omega]

theorem high_mask_nat (x : U64) :
    (x &&& (18446744073709551552#64)).toNat = 64*(x.toNat/64) := by
  rw [high_mask, BitVec.toNat_shiftLeft, BitVec.toNat_ushiftRight]
  simp only [Nat.shiftRight_eq_div_pow, Nat.shiftLeft_eq, Nat.reducePow]
  have hh : (x.toNat / 64) * 64 < 2^64 := by have := x.isLt; omega
  rw [Nat.mod_eq_of_lt hh]
  omega

end Validator.Showcase.Utf8Layer
