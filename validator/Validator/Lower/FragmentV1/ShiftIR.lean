import Validator.Lower.FragmentV1.ComparisonIR

/-!
[inferred] Independently typed shift counts use the IR's admitted bound;
sign extension and final truncation commute with the scalar shift semantics.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — machine count masking must not weaken the source guard.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

theorem narrow_shiftLeft (width : Width) (a : BitVec width.bits) (count : Nat) :
    ((a.setWidth 64 <<< count).setWidth width.bits).setWidth 64 =
      (a <<< count).setWidth 64 := by
  rw [BitVec.setWidth_shiftLeft_of_le (width_le64 width),
    BitVec.setWidth_setWidth_of_le _ (width_le64 width), BitVec.setWidth_eq]

theorem narrow_shiftRight (width : Width) (a : BitVec width.bits) (count : Nat) :
    ((a.setWidth 64 >>> count).setWidth width.bits).setWidth 64 =
      (a >>> count).setWidth 64 := by
  rw [← BitVec.setWidth_ushiftRight (width_le64 width),
    BitVec.setWidth_setWidth_of_le _ (width_le64 width), BitVec.setWidth_eq]

theorem signExtend_msb (width : Width) (a : BitVec width.bits) :
    (a.signExtend 64).msb = a.msb := by
  have hw : 0 < width.bits := by cases width <;> decide
  rw [BitVec.msb_eq_getLsbD_last, BitVec.getLsbD_signExtend]
  by_cases h : 63 < width.bits
  · have he : width = .w64 := by cases width <;> simp_all [Width.bits]
    subst width
    rfl
  · simp [h]

theorem narrow_arithmeticRight (width : Width) (a : BitVec width.bits) (count : Nat) :
    ((a.signExtend 64).sshiftRight count).setWidth width.bits = a.sshiftRight count := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  have hw := width_le64 width
  have hi64 : i < 64 := Nat.lt_of_lt_of_le hi (width_le64 width)
  simp only [BitVec.getLsbD_setWidth, BitVec.getLsbD_sshiftRight,
    BitVec.getLsbD_signExtend, signExtend_msb, hi, Nat.not_le_of_lt hi,
    Nat.not_le_of_lt hi64, decide_true, decide_false, Bool.not_false, Bool.true_and]
  by_cases h : count+i < width.bits
  · simp [h, show count+i < 64 by omega]
  · by_cases h64 : count+i < 64 <;> simp [h, h64]

def shiftCode (width : Width) (sign : Signedness) (left : Bool) : List Arm64.Instr :=
  (if left then [] else signedCode width sign 0) ++
    [variableShift (if left then .lsl else if sign == .signed then .asr else .lsr) 0 0 1] ++
    normalizeCode width 0

def shiftValue (sign : Signedness) (left : Bool) {n : Nat} (a : BitVec n) (count : Nat) : BitVec n :=
  if left then a <<< count else if sign == .signed then a.sshiftRight count else a >>> count

theorem shiftCode_value (s : Arm64.State) (width countWidth : Width) (sign : Signedness)
    (left : Bool) (a : BitVec width.bits) (count : BitVec countWidth.bits)
    (ha : s.x 0 = a.setWidth 64) (hc : s.x 1 = count.setWidth 64)
    (hbound : count.toNat < width.bits) :
    (Lower.execList (shiftCode width sign left) s).x 0 =
      valueBits (.bits width (shiftValue sign left a count.toNat)) := by
  have hcount : (s.x 1).toNat = count.toNat := by
    rw [hc, BitVec.toNat_setWidth_of_le (width_le64 countWidth)]
  have hb64 : count.toNat < 64 := Nat.lt_of_lt_of_le hbound (width_le64 width)
  cases left
  · have h1 := signedCode_other s width sign 0 1 (by decide)
    have hb : ((Lower.execList (signedCode width sign 0) s).x 1).toNat < 64 := by
      rw [h1, hcount]; exact hb64
    simp only [shiftCode, Bool.false_eq_true, ite_false, Lower.execList_append,
      normalizeCode_value, Lower.execList_cons, Lower.execList_nil,
      variableShift_correct _ _ _ _ _ hb, write_reg_same, h1, hcount,
      signedCode_input _ _ _ _ _ ha]
    cases sign
    · exact narrow_shiftRight width a count.toNat
    · exact congrArg (BitVec.setWidth 64) (narrow_arithmeticRight width a count.toNat)
  · have hb : (s.x 1).toNat < 64 := by rw [hcount]; exact hb64
    simpa only [shiftCode, ite_true, List.nil_append, Lower.execList_append,
      normalizeCode_value, Lower.execList_cons, Lower.execList_nil,
      variableShift_correct _ _ _ _ _ hb, write_reg_same, ha, hcount,
      Arm64.shift, valueBits, shiftValue] using narrow_shiftLeft width a count.toNat

theorem shift_evalBinary (width countWidth : Width) (sign : Signedness) (left : Bool)
    (a : BitVec width.bits) (count : BitVec countWidth.bits)
    (hbound : count.toNat < width.bits) :
    evalBinary (if left then .shl else .shr) sign (.bits width a) (.bits countWidth count) =
      .ok (.bits width (shiftValue sign left a count.toNat)) := by
  cases left <;> cases sign <;>
    simp [evalBinary, shiftValue, show ¬ count.toNat ≥ width.bits by omega,
      pure, Except.pure, show (BinOp.shl == BinOp.shl) = true by rfl,
      show (BinOp.shr == BinOp.shl) = false by rfl,
      show (BinOp.shr == BinOp.shr) = true by rfl]

#print axioms shiftCode_value
#print axioms shift_evalBinary
end Recipe
end Validator.Lower.FragmentV1
