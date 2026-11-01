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
