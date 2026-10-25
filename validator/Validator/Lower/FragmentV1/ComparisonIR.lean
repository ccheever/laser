import Validator.Lower.FragmentV1.ScalarIR

/-!
[inferred] All six comparison recipes are connected to the frozen IR's
signed and unsigned mathematical interpretations at every scalar width.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — comparisons extend operands before interpreting flags.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

@[local simp] theorem binop_beq (a b : BinOp) : (a == b) = decide (a = b) := by
  cases a <;> cases b <;> rfl

inductive CompareOp where
  | eq | ne | lt | le | gt | ge
  deriving DecidableEq

def CompareOp.ir : CompareOp → BinOp
  | .eq => .eq | .ne => .ne | .lt => .lt | .le => .le | .gt => .gt | .ge => .ge

def CompareOp.condition (op : CompareOp) (sign : Signedness) : Fin 14 :=
  match op with
  | .eq => ⟨0, by decide⟩ | .ne => ⟨1, by decide⟩
  | .lt => ⟨if sign == .signed then 11 else 3, by cases sign <;> decide⟩
  | .le => ⟨if sign == .signed then 13 else 9, by cases sign <;> decide⟩
  | .gt => ⟨if sign == .signed then 12 else 8, by cases sign <;> decide⟩
  | .ge => ⟨if sign == .signed then 10 else 2, by cases sign <;> decide⟩

def CompareOp.value {n : Nat} (op : CompareOp) (sign : Signedness) (a b : BitVec n) : Bool :=
  match op with
  | .eq => a == b | .ne => a != b
  | .lt => decide (integer sign a < integer sign b)
  | .le => decide (integer sign a ≤ integer sign b)
  | .gt => decide (integer sign a > integer sign b)
  | .ge => decide (integer sign a ≥ integer sign b)

theorem signedCode_other (s : Arm64.State) (width : Width) (sign : Signedness)
    (dst q : Fin 31) (h : q ≠ dst) :
    (Lower.execList (signedCode width sign dst) s).x q = s.x q := by
  unfold signedCode
  split <;> simp [Arm64.execBitfield, Arm64.State.write, Arm64.Width.bits,
    write_reg_other, h]

theorem signedCode_mem (s : Arm64.State) (width : Width) (sign : Signedness) (dst : Fin 31) :
    (Lower.execList (signedCode width sign dst) s).mem = s.mem := by
  unfold signedCode
  split <;> simp [Arm64.execBitfield, Arm64.State.write, Arm64.Width.bits, Arm64.State.writeX]

theorem conditionCode_other (s : Arm64.State) (dst q : Fin 31) (cond : Fin 14) (h : q ≠ dst) :
    (Arm64.exec (conditionCode dst cond) s).x q = s.x q := by
  simp [conditionCode, Arm64.State.read, Arm64.State.write, Arm64.Width.bits,
    Arm64.State.readX, write_reg_other, h]

theorem conditionCode_mem (s : Arm64.State) (dst : Fin 31) (cond : Fin 14) :
    (Arm64.exec (conditionCode dst cond) s).mem = s.mem := by
  simp [conditionCode, Arm64.State.read, Arm64.State.write, Arm64.Width.bits,
    Arm64.State.readX, Arm64.State.writeX]

theorem extended_eq (width : Width) (sign : Signedness) (a b : BitVec width.bits) :
    (extended width sign a == extended width sign b) = (a == b) := by
  cases sign
  · apply Bool.eq_iff_iff.mpr
    simp only [extended, signedness_beq, reduceCtorEq, decide_false, ite_false, beq_iff_eq]
    constructor
    · intro h
      have ht := congrArg (BitVec.setWidth width.bits) h
      simpa only [BitVec.setWidth_setWidth_of_le _ (width_le64 width), BitVec.setWidth_eq] using ht
    · exact congrArg (BitVec.setWidth 64)
  · apply Bool.eq_iff_iff.mpr
    simp only [extended, signedness_beq, decide_true, ite_true, beq_iff_eq]
    constructor
    · intro h
      apply BitVec.toInt_inj.mp
      simpa only [BitVec.toInt_signExtend_of_le (width_le64 width)] using congrArg BitVec.toInt h
    · exact congrArg (BitVec.signExtend 64)

theorem comparison_extended (op : CompareOp) (width : Width) (sign : Signedness)
    (a b : BitVec width.bits) :
    Arm64.condition (Arm64.addWithCarry (extended width sign a)
      (~~~extended width sign b) true).2 (BitVec.ofNat 4 (op.condition sign).val) =
      op.value sign a b := by
  have h := comparison_condition op.ir sign (extended width sign a) (extended width sign b)
    (by cases op <;> simp [CompareOp.ir])
  cases op
  all_goals simp only [CompareOp.ir, CompareOp.condition, CompareOp.value] at h ⊢
  all_goals try simp only [extended_eq, bne] at h
  all_goals cases sign
  all_goals simpa [extended, integer, Fin.ofNat, bne, BitVec.toNat_setWidth_of_le (width_le64 width),
    BitVec.toInt_signExtend_of_le (width_le64 width)] using h

def comparisonCode (width : Width) (sign : Signedness) (op : CompareOp) : List Arm64.Instr :=
  signedCode width sign 0 ++ signedCode width sign 1 ++
    [comparison 0 1, conditionCode 0 (op.condition sign)]

theorem comparisonCode_other (s : Arm64.State) (width : Width) (sign : Signedness)
    (op : CompareOp) (q : Fin 31) (h0 : q ≠ 0) (h1 : q ≠ 1) :
    (Lower.execList (comparisonCode width sign op) s).x q = s.x q := by
  simp [comparisonCode, conditionCode_other, comparison_correct, signedCode_other, h0, h1]

theorem comparisonCode_mem (s : Arm64.State) (width : Width) (sign : Signedness) (op : CompareOp) :
    (Lower.execList (comparisonCode width sign op) s).mem = s.mem := by
  simp [comparisonCode, conditionCode_mem, comparison_correct, signedCode_mem]

theorem comparisonCode_value (s : Arm64.State) (width : Width) (sign : Signedness)
    (op : CompareOp) (a b : BitVec width.bits)
    (ha : s.x 0 = a.setWidth 64) (hb : s.x 1 = b.setWidth 64) :
    (Lower.execList (comparisonCode width sign op) s).x 0 =
      valueBits (.bool (op.value sign a b)) := by
  have hfirst := signedCode_input s width sign 0 a ha
  have hsecond := signedCode_input (Lower.execList (signedCode width sign 0) s) width sign 1 b
    ((signedCode_other s width sign 0 1 (by decide)).trans hb)
  have hleft := signedCode_other (Lower.execList (signedCode width sign 0) s) width sign 1 0 (by decide)
  simp only [comparisonCode, Lower.execList_append, Lower.execList_cons, Lower.execList_nil,
    conditionCode_correct, comparison_correct]
  rw [hleft, hfirst, hsecond, comparison_extended]
  rfl

theorem comparison_evalBinary (op : CompareOp) (width : Width) (sign : Signedness)
    (a b : BitVec width.bits) :
    evalBinary op.ir sign (.bits width a) (.bits width b) = .ok (.bool (op.value sign a b)) := by
  cases op <;> cases sign <;> simp [evalBinary, CompareOp.ir, CompareOp.value,
    pure, Except.pure]

#print axioms comparisonCode_value
#print axioms comparison_evalBinary
end Recipe
end Validator.Lower.FragmentV1
