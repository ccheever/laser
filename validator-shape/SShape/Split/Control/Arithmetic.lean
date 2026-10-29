import SShape.ScalarLemmas

/-! [inferred] The ASCII folding identity holds on arbitrary 64-bit operands.
This gives a stronger route than inferring a byte origin from finite tests.
-- @ref LLP 0002.003#34-producers — prove the arithmetic predicate used by the four actual CFG replacements.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

 theorem letter_cases : (List.range 123).all (fun n => let value := BitVec.ofNat 64 n
    decide ((((65 ≤ value ∧ value ≤ 90) ∨ (97 ≤ value ∧ value ≤ 122))) ↔
      (value ||| 32)-97 ≤ 25)) = true := by decide +kernel

 theorem letter_fold (value : BitVec 64) :
    ((65 ≤ value ∧ value ≤ 90) ∨ (97 ≤ value ∧ value ≤ 122)) ↔
      (value ||| 32)-97 ≤ 25 := by
  by_cases small : value.toNat < 123
  · have checked := of_decide_eq_true (List.all_eq_true.mp letter_cases value.toNat (List.mem_range.mpr small))
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using checked
  · have monotone : value ≤ value ||| 32 := by
      change value.toNat ≤ (value ||| 32).toNat
      exact Nat.left_le_or
    bv_omega

@[simp] theorem carry_true (a b : BitVec 64) :
    (Arm64.addWithCarry a b true).2.c = decide ((~~~b) ≤ a) := by
  simpa only [BitVec.not_not] using Lower.sub_carry a (~~~b)

@[simp] theorem zero_true (a b : BitVec 64) :
    (Arm64.addWithCarry a b true).2.z = (a == ~~~b) := by
  simpa only [BitVec.not_not] using Lower.sub_zero a (~~~b)

@[simp] theorem value_true (a b : BitVec 64) :
    (Arm64.addWithCarry a b true).1 = a-~~~b := by
  simpa only [BitVec.not_not] using Lower.sub_value a (~~~b)

end SShape.Split.Control
