import Validator.Lower.FragmentV1.Scalar

/-!
[inferred] Scalar operator rules for B2's x0/x1 expression convention. Signed
comparison flags are related to mathematical integers without bit-blasting or
native evaluation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — signed/unsigned operator semantics.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Recipe
set_option backward.isDefEq.respectTransparency false

def negate (dst : Fin 31) : Arm64.Instr :=
  .addSub .x64 true false (reg dst) 31 (.shifted (reg dst) .lsl 0)

def complement (dst : Fin 31) : Arm64.Instr :=
  .logical .x64 .orr true (reg dst) 31 (.shifted (reg dst) .lsl 0)

theorem negate_correct (s : Arm64.State) (dst : Fin 31) :
    Arm64.exec (negate dst) s = {s.writeX (reg dst) (-s.x dst) with pc := s.pc+4} := by
  simp [negate, Arm64.execAdd, Arm64.operand, Arm64.shift,
    Arm64.State.read, Arm64.State.write, Arm64.Width.bits,
    Arm64.State.readX, Lower.sub_value]

theorem complement_correct (s : Arm64.State) (dst : Fin 31) :
    Arm64.exec (complement dst) s = {s.writeX (reg dst) (~~~s.x dst) with pc := s.pc+4} := by
  simp [complement, Arm64.execLogical, Arm64.operand, Arm64.shift,
    Arm64.State.read, Arm64.State.write, Arm64.Width.bits, Arm64.State.readX]

def comparison (lhs rhs : Fin 31) : Arm64.Instr :=
  .addSub .x64 true true 31 (reg lhs) (.shifted (reg rhs) .lsl 0)

theorem comparison_correct (s : Arm64.State) (lhs rhs : Fin 31) :
    Arm64.exec (comparison lhs rhs) s =
      {s with flags := (Arm64.addWithCarry (s.x lhs) (~~~s.x rhs) true).2, pc := s.pc+4} := by
  simp [comparison, Arm64.execAdd, Arm64.operand, Arm64.shift,
    Arm64.State.read, Arm64.State.write, Arm64.Width.bits, Arm64.State.writeX]

theorem sub_signed_lt (a b : Addr) :
    ((Arm64.addWithCarry a (~~~b) true).2.n !=
      (Arm64.addWithCarry a (~~~b) true).2.v) = decide (a.toInt < b.toInt) := by
  change (((Arm64.addWithCarry a (~~~b) true).1).msb !=
    ((a.msb == (~~~b).msb) && (((Arm64.addWithCarry a (~~~b) true).1).msb != a.msb))) = _
  rw [Lower.sub_value]
  have ha := a.isLt
  have hb := b.isLt
  cases h₁ : a.msb <;> cases h₂ : b.msb <;> cases h₃ : (a-b).msb
  all_goals simp [BitVec.msb_not, h₁, h₂, h₃, BitVec.toInt_eq_msb_cond]
  all_goals have hma := (BitVec.msb_eq_decide (x := a)).symm
  all_goals have hmb := (BitVec.msb_eq_decide (x := b)).symm
  all_goals have hm := (BitVec.msb_eq_decide (x := a-b)).symm
  all_goals simp only [h₁, h₂, h₃, BitVec.toNat_sub, Nat.reduceSub, Nat.reducePow,
    decide_eq_false_iff_not, decide_eq_true_eq] at hma hmb hm
  all_goals omega

theorem sub_signed_ge (a b : Addr) :
    ((Arm64.addWithCarry a (~~~b) true).2.n ==
      (Arm64.addWithCarry a (~~~b) true).2.v) = decide (b.toInt ≤ a.toInt) := by
  have hbool (x y : Bool) : (x == y) = !(x != y) := by cases x <;> cases y <;> rfl
  rw [hbool, sub_signed_lt]
  apply Bool.eq_iff_iff.mpr
  simp <;> omega

/-- All six actual comparison conditions, on extended 64-bit operands. -/
theorem comparison_condition (op : BinOp) (sign : Signedness) (a b : Addr)
    (hop : op = .eq ∨ op = .ne ∨ op = .lt ∨ op = .le ∨ op = .gt ∨ op = .ge) :
    Arm64.condition (Arm64.addWithCarry a (~~~b) true).2
      (BitVec.ofNat 4 (match op with
        | .eq => 0 | .ne => 1 | .lt => if sign == .signed then 11 else 3
        | .le => if sign == .signed then 13 else 9
        | .gt => if sign == .signed then 12 else 8
        | .ge => if sign == .signed then 10 else 2 | _ => 0)) =
    (match op with
      | .eq => a == b | .ne => a != b
      | .lt => decide (if sign == .signed then a.toInt < b.toInt else a.toNat < b.toNat)
      | .le => decide (if sign == .signed then a.toInt ≤ b.toInt else a.toNat ≤ b.toNat)
      | .gt => decide (if sign == .signed then a.toInt > b.toInt else a.toNat > b.toNat)
      | .ge => decide (if sign == .signed then a.toInt ≥ b.toInt else a.toNat ≥ b.toNat)
      | _ => false) := by
  have heqNat : (a == b) = decide (a.toNat = b.toNat) := by
    apply Bool.eq_iff_iff.mpr
    simp only [beq_iff_eq, decide_eq_true_eq, BitVec.toNat_inj]
  have heqInt : (a == b) = decide (a.toInt = b.toInt) := by
    apply Bool.eq_iff_iff.mpr
    simp only [beq_iff_eq, decide_eq_true_eq, BitVec.toInt_inj]
  rcases hop with h | h | h | h | h | h <;> subst op
  all_goals cases sign
  all_goals simp [Arm64.condition, Lower.sub_zero, Lower.sub_carry,
    sub_signed_lt, sub_signed_ge, BitVec.le_def, BitVec.lt_def]
  all_goals solve
    | simp [bne]
    | (rw [heqNat]; apply Bool.eq_iff_iff.mpr; simp <;> omega)
    | (rw [heqInt]; apply Bool.eq_iff_iff.mpr; simp <;> omega)
    | (apply Bool.eq_iff_iff.mpr; simp <;> omega)

#print axioms sub_signed_lt
#print axioms comparison_condition
end Recipe
end Validator.Lower.FragmentV1
