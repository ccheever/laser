import Lz4W.Paths.LWords

/-! [inferred] Unsigned arithmetic used by the literal guards and copy loops.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — no-wrap buffer cursors.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

@[simp] theorem fin31_0 : (0 : Fin 31).val = 0 := rfl
@[simp] theorem fin31_1 : (1 : Fin 31).val = 1 := rfl
@[simp] theorem fin31_2 : (2 : Fin 31).val = 2 := rfl
@[simp] theorem fin31_3 : (3 : Fin 31).val = 3 := rfl
@[simp] theorem fin31_4 : (4 : Fin 31).val = 4 := rfl
@[simp] theorem fin31_5 : (5 : Fin 31).val = 5 := rfl
@[simp] theorem fin31_6 : (6 : Fin 31).val = 6 := rfl
@[simp] theorem fin31_7 : (7 : Fin 31).val = 7 := rfl
@[simp] theorem fin31_10 : (10 : Fin 31).val = 10 := rfl
@[simp] theorem fin31_11 : (11 : Fin 31).val = 11 := rfl
@[simp] theorem fin31_12 : (12 : Fin 31).val = 12 := rfl
@[simp] theorem fin31_13 : (13 : Fin 31).val = 13 := rfl
@[simp] theorem fin31_16 : (16 : Fin 31).val = 16 := rfl
@[simp] theorem fin31_17 : (17 : Fin 31).val = 17 := rfl

@[simp] theorem condition_eq (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 0#4 = (a == b) := by
  simp [condition, Lower.sub_zero]

@[simp] theorem condition_hs (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 2#4 = decide (b.toNat ≤ a.toNat) := by
  simp [condition, Lower.sub_carry, BitVec.le_def]

@[simp] theorem condition_lo (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 3#4 = decide (a.toNat < b.toNat) := by
  simpa [Lower.condCode, BitVec.lt_def] using Lower.condition_sub .lo a b

@[simp] theorem condition_hi (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 8#4 = decide (b.toNat < a.toNat) := by
  have he : condition (addWithCarry a (~~~b) true).2 8#4 =
      !condition (addWithCarry a (~~~b) true).2 9#4 := by simp [condition]
  rw [he, show condition (addWithCarry a (~~~b) true).2 9#4 = decide (a ≤ b) from
    Lower.condition_sub .ls a b]
  apply Bool.eq_iff_iff.mpr
  simp only [Bool.not_eq_true', decide_eq_false_iff_not, decide_eq_true_eq, BitVec.le_def]
  omega

@[simp] theorem condition_ls (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 9#4 = decide (a.toNat ≤ b.toNat) := by
  simpa [Lower.condCode, BitVec.le_def] using Lower.condition_sub .ls a b

theorem ptr_sub_ptr (base : Addr) (n p : Nat) (hp : p ≤ n) (hb : p < 2^64) :
    ptr base n - ptr base p = BitVec.ofNat 64 (n-p) := by
  rw [← BitVec.ofNat_sub_ofNat_of_le n p hb hp]
  apply (BitVec.add_left_inj (ptr base p)).mp
  rw [BitVec.sub_add_cancel]
  simp only [ptr]
  rw [BitVec.add_comm base (BitVec.ofNat 64 p), ← BitVec.add_assoc,
    BitVec.sub_add_cancel, BitVec.add_comm]

theorem ptr_lt_ptr (base : Addr) (n p q : Nat) (hn : NoWrap base n)
    (hp : p ≤ n) (hq : q ≤ n) :
    (ptr base p).toNat < (ptr base q).toNat ↔ p < q := by
  unfold NoWrap at hn
  rw [ptr_toNat _ _ (by omega), ptr_toNat _ _ (by omega)]
  omega

theorem ptr_eq_ptr (base : Addr) (n p q : Nat) (hn : NoWrap base n)
    (hp : p ≤ n) (hq : q ≤ n) :
    ptr base p = ptr base q ↔ p = q := by
  constructor
  · intro he
    have hn' := hn
    unfold NoWrap at hn'
    exact ptr_injective _ (by omega) (by omega) he
  · intro he; rw [he]

def operandSP : Operand → Bool
  | .shifted .. => false
  | _ => true

def cmpFlags (a b : Addr) : Flags := (addWithCarry a (~~~b) true).2

@[simp] theorem exec_cmp (s : State) (rn : Reg) (rhs : Operand) :
    exec (.addSub .x64 true true 31 rn rhs) s =
      {s with flags := cmpFlags (s.readX rn (operandSP rhs)) ((operand s .x64 rhs).setWidth 64), pc := s.pc+4} := by
  cases rhs <;> simp [execAdd, State.read, State.write, State.writeX, operandSP, Width.bits, cmpFlags]

@[simp] theorem exec_sub (s : State) (rd rn : Reg) (rhs : Operand) :
    exec (.addSub .x64 true false rd rn rhs) s =
      {s.writeX rd (s.readX rn (operandSP rhs) - (operand s .x64 rhs).setWidth 64)
        (operandSP rhs) with pc := s.pc+4} := by
  cases rhs <;> simp [execAdd, State.read, State.write, Lower.sub_value, operandSP, Width.bits]

@[simp] theorem exec_add (s : State) (rd rn : Reg) (rhs : Operand) :
    exec (.addSub .x64 false false rd rn rhs) s =
      {s.writeX rd (s.readX rn (operandSP rhs) + (operand s .x64 rhs).setWidth 64)
        (operandSP rhs) with pc := s.pc+4} := by
  cases rhs <;> simp [execAdd, State.read, State.write, Lower.add_value, operandSP, Width.bits]

end Lz4W.Paths.L
