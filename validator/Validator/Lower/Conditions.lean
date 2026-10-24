import Validator.Lower.Instructions

/-!
[inferred] Unsigned CMP flags, reusable by branches and CSEL. The carry proof
uses a 65-bit sum, so unsigned overflow is explicit rather than assumed.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — scalar conditions.
-/
namespace Validator.Lower
set_option backward.isDefEq.respectTransparency false

theorem sub_zero (a b : BitVec 64) : (Arm64.addWithCarry a (~~~b) true).2.z = (a == b) := by
  change ((Arm64.addWithCarry a (~~~b) true).1 == 0) = _
  rw [sub_value]
  simp [BEq.beq, BitVec.sub_eq_iff_eq_add]

theorem sub_carry (a b : BitVec 64) :
    (Arm64.addWithCarry a (~~~b) true).2.c = decide (b ≤ a) := by
  have ha := a.isLt
  have hb := b.isLt
  let wide := a.setWidth 65 + (~~~b).setWidth 65 + (1#65)
  have he : wide.toNat = a.toNat + (2^64-1-b.toNat) + 1 := by
    simp only [wide, BitVec.toNat_add, BitVec.toNat_setWidth, BitVec.toNat_not,
      BitVec.toNat_ofNat]
    omega
  change wide.getLsbD 64 = _
  change wide.toNat.testBit 64 = _
  rw [he, Nat.testBit_eq_decide_div_mod_eq]
  simp only [BitVec.le_def]
  congr 1
  apply propext
  omega

theorem condition_sub (op : Showcase.Cmp) (a b : BitVec 64) :
    Arm64.condition (Arm64.addWithCarry a (~~~b) true).2 (condCode op) =
      (match op with | .eq => a == b | .ne => a != b | .lo => decide (a < b) | .ls => decide (a ≤ b)) := by
  cases op <;> simp [Arm64.condition, condCode, sub_zero, sub_carry,
    Bool.not_and, BitVec.le_def, BitVec.lt_def]
  all_goals apply Bool.eq_iff_iff.mpr
  all_goals simp only [Bool.not_eq_true', Bool.not_eq_false', Bool.or_eq_true,
    decide_eq_true_eq, decide_eq_false_iff_not, bne, beq_iff_eq]
  all_goals try simp only [← BitVec.toNat_inj] at *
  all_goals omega

theorem cmp_view (c : Showcase.Cond) (s : Arm64.State) : view (Arm64.exec (cmp c) s) = view s := by
  rcases c with ⟨op, lhs, rhs⟩
  cases rhs <;> simp [cmp, operand, Arm64.execAdd, Arm64.State.write,
    Arm64.Width.bits, Arm64.State.writeX, view]

theorem cmp_condition (c : Showcase.Cond) (s : Arm64.State) :
    Arm64.condition (Arm64.exec (cmp c) s).flags (condCode c.op) = c.eval (view s) := by
  rcases c with ⟨op, lhs, rhs⟩
  cases rhs <;> simp [cmp, operand, Arm64.execAdd, Arm64.State.read, Arm64.Width.bits,
    Arm64.operand, Arm64.shift, BitVec.shiftLeft_zero, condition_sub, Showcase.Cond.eval,
    Showcase.Arg.eval]
  all_goals cases op <;> rfl

theorem select_correct (d : Showcase.XReg) (c : Showcase.Cond) (a b : Showcase.XReg) :
    Correct (.select d c a b) := by
  intro s
  simp [lower, Arm64.State.read, Arm64.State.write, Arm64.Width.bits,
    cmp_condition, cmp_view, Showcase.Instr.eval]

#print axioms select_correct
#print axioms sub_zero
#print axioms sub_carry
#print axioms condition_sub
#print axioms cmp_view
#print axioms cmp_condition
end Validator.Lower
