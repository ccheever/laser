import Validator.Lower.FragmentV1.ScalarExtras

/-!
[inferred] Connect cast and leading/trailing-zero recipes to the exact frozen
IR value representation, rather than only to raw 64-bit register algebra.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — casts interpret source signedness and counts return w32.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Recipe
set_option backward.isDefEq.respectTransparency false

theorem width_le64 (width : Width) : width.bits ≤ 64 := by cases width <;> decide

theorem signExtend_truncate {n : Nat} (v : BitVec n) (target : Nat) (ht : target ≤ 64) :
    (v.signExtend 64).setWidth target = v.signExtend target := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp only [BitVec.getLsbD_setWidth, BitVec.getLsbD_signExtend]
  simp [hi, show i < 64 by omega]

def extended (width : Width) (sign : Signedness) (v : BitVec width.bits) : Addr :=
  if sign == .signed then v.signExtend 64 else v.setWidth 64

theorem extended_integer (width : Width) (sign : Signedness) (v : BitVec width.bits) :
    extended width sign v = BitVec.ofInt 64 (integer sign v) := by
  cases sign
  · change v.setWidth 64 = BitVec.ofInt 64 (Int.ofNat v.toNat)
    have hnat : BitVec.ofInt 64 (Int.ofNat v.toNat) = BitVec.ofNat 64 v.toNat :=
      BitVec.ofInt_natCast 64 v.toNat
    apply Eq.trans _ hnat.symm
    apply BitVec.eq_of_toNat_eq
    simp only [BitVec.toNat_setWidth, BitVec.toNat_ofNat]
  · rfl

theorem signedCode_input (s : Arm64.State) (width : Width) (sign : Signedness)
    (r : Fin 31) (v : BitVec width.bits) (h : s.x r = v.setWidth 64) :
    (Lower.execList (signedCode width sign r) s).x r = extended width sign v := by
  rw [signedCode_value, h]
  simp [extended, BitVec.setWidth_setWidth_of_le _ (width_le64 width)]

def castCode (source target : Width) (sign : Signedness) : List Arm64.Instr :=
  signedCode source sign 0 ++ normalizeCode target 0

theorem castCode_value (s : Arm64.State) (source target : Width) (sign : Signedness)
    (v : BitVec source.bits) (h : s.x 0 = v.setWidth 64) :
    (Lower.execList (castCode source target sign) s).x 0 =
      valueBits (.bits target (BitVec.ofInt target.bits (integer sign v))) := by
  rw [castCode, Lower.execList_append, normalizeCode_value, signedCode_input _ _ _ _ _ h]
  cases sign
  · change ((v.setWidth 64).setWidth target.bits).setWidth 64 =
      (BitVec.ofInt target.bits (Int.ofNat v.toNat)).setWidth 64
    rw [BitVec.setWidth_setWidth_of_le _ (width_le64 target)]
    have hnat : BitVec.ofInt target.bits (Int.ofNat v.toNat) = BitVec.ofNat target.bits v.toNat :=
      BitVec.ofInt_natCast target.bits v.toNat
    apply congrArg (BitVec.setWidth 64)
    apply Eq.trans _ hnat.symm
    apply BitVec.eq_of_toNat_eq
    simp only [BitVec.toNat_setWidth, BitVec.toNat_ofNat]
  · change ((v.signExtend 64).setWidth target.bits).setWidth 64 = _
    rw [signExtend_truncate _ _ (width_le64 target)]
    rfl

theorem truncate32_restore (v : Addr) (h : v.toNat < 2^32) :
    (v.setWidth 32).setWidth 64 = v := by
  apply BitVec.eq_of_toNat_eq
  simp only [BitVec.toNat_setWidth, Nat.mod_eq_of_lt h, Nat.mod_eq_of_lt v.isLt]

def unaryCountCode (width : Width) (sign : Signedness) (trailing : Bool) : List Arm64.Instr :=
  signedCode width sign 0 ++ countCode trailing 0

theorem unaryCountCode_value (s : Arm64.State) (width : Width) (sign : Signedness)
    (trailing : Bool) (v : BitVec width.bits) (h : s.x 0 = v.setWidth 64) :
    (Lower.execList (unaryCountCode width sign trailing) s).x 0 =
      valueBits (.bits .w32 ((if trailing then (BitVec.ofInt 64 (integer sign v)).ctz
        else (BitVec.ofInt 64 (integer sign v)).clz).setWidth 32)) := by
  rw [unaryCountCode, Lower.execList_append, countCode_value, signedCode_input _ _ _ _ _ h,
    extended_integer]
  exact (truncate32_restore _ (count_fits32 _ trailing)).symm

#print axioms castCode_value
#print axioms unaryCountCode_value
end Recipe
end Validator.Lower.FragmentV1
