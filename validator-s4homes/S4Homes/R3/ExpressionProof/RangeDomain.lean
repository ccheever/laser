import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.BinaryPure

/-!
[observed] Adapted from `Simulation/Expressions/RangeDomain.lean`; S3 remains unchanged.
[inferred] Mathematical bounds used by inRange's clamped comparisons. Every
materialized bound is representable with the comparison's signedness.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — inRange checks mathematical integers without wrapped bounds.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def domainLo (width : Width) (sign : Signedness) : Int :=
  if sign == .signed then -(2^(width.bits-1) : Nat) else 0

def domainHi (width : Width) (sign : Signedness) : Int :=
  if sign == .signed then (2^(width.bits-1) : Nat)-1 else (2^width.bits : Nat)-1

theorem integer_domain (width : Width) (sign : Signedness) (bits : BitVec width.bits) :
    domainLo width sign ≤ integer sign bits ∧ integer sign bits ≤ domainHi width sign := by
  cases sign
  · have hb := bits.isLt
    cases width <;> simp [domainLo,domainHi,integer,Width.bits] at * <;> omega
  · have hlo := BitVec.le_toInt bits
    have hhi := BitVec.toInt_le (x := bits)
    cases width <;> simp [domainLo,domainHi,integer,Width.bits] at * <;> omega

def Represents (sign : Signedness) (bits : Addr) (value : Int) : Prop :=
  if sign == .signed then bits.toInt = value else (bits.toNat : Int) = value

theorem represents_of_domain (width : Width) (sign : Signedness) (value : Int)
    (hl : domainLo width sign ≤ value) (hh : value ≤ domainHi width sign) :
    Represents sign (BitVec.ofInt 64 value) value := by
  cases sign
  · have hzero : 0 ≤ value := by simpa [domainLo] using hl
    have hbound : value < (2^64 : Nat) := by
      cases width <;> simp [domainHi,Width.bits] at hh <;> omega
    change ((BitVec.ofInt 64 value).toNat : Int) = value
    rw [BitVec.toNat_ofInt,Int.emod_eq_of_lt hzero hbound]
    exact Int.toNat_of_nonneg hzero
  · have hlo : -(2^63 : Int) ≤ value := by
      cases width <;> simp [domainLo,Width.bits] at hl <;> omega
    have hhi : value < (2^63 : Int) := by
      cases width <;> simp [domainHi,Width.bits] at hh <;> omega
    change (BitVec.ofInt 64 value).toInt = value
    exact BitVec.toInt_ofInt_eq_self (by decide) hlo hhi

def rangeCondition (sign : Signedness) (upper : Bool) : BitVec 4 :=
  BitVec.ofNat 4 (comparisonCondition (if upper then .gt else .lt) sign)

theorem range_condition (sign : Signedness) (upper : Bool) (a b : Addr) (x bound : Int)
    (ha : Represents sign a x) (hb : Represents sign b bound) :
    Arm64.condition (Arm64.addWithCarry a (~~~b) true).2 (rangeCondition sign upper) =
      decide (if upper then bound < x else x < bound) := by
  have hc := comparison_condition (if upper then .gt else .lt) sign a b (by cases upper <;> simp)
  cases sign <;> cases upper
  all_goals
    simp [Represents] at ha hb
    simp [rangeCondition,comparisonCondition] at hc ⊢
    apply Bool.eq_iff_iff.mpr
    rw [hc]
    simp only [decide_eq_true_eq]
    omega

theorem range_flags (sign : Signedness) (upper : Bool) (width : Width) (x bound : Int)
    (s : Arm64.State) (hx : s.x 0 = BitVec.ofInt 64 x)
    (hxl : domainLo width sign ≤ x) (hxh : x ≤ domainHi width sign)
    (hbl : domainLo width sign ≤ bound) (hbh : bound ≤ domainHi width sign) :
    Arm64.condition (Lower.execList (compactConstant 1 (BitVec.ofInt 64 bound) ++ [comparison 0 1]) s).flags
      (rangeCondition sign upper) = decide (if upper then bound < x else x < bound) := by
  simp only [Lower.execList_append,Lower.execList_cons,Lower.execList_nil,comparison_correct,
    compactConstant_value,compactConstant_other _ 1 0 _ (by decide),hx]
  exact range_condition sign upper _ _ x bound (represents_of_domain width sign x hxl hxh)
    (represents_of_domain width sign bound hbl hbh)

#print axioms range_flags
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
