import Lz4W.Machine
import Validator.Lower.Conditions
import Validator.Lower.ExecRules

/-! [inferred] Scalar arithmetic and finite word traces for slice E.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — certify actual fetched words.
-/
namespace Lz4W.Paths.E
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

@[simp] theorem add_result {n : Nat} (a b : BitVec n) :
    (addWithCarry a b false).1 = a + b := by
  simp [addWithCarry, BitVec.setWidth_add, BitVec.setWidth_setWidth_of_le]

@[simp] theorem exec_cmp (s : State) (w : Width) (rn : Reg) (rhs : Operand) :
    exec (.addSub w true true 31 rn rhs) s =
      {s with flags := (addWithCarry
        (s.read w rn (match rhs with | .shifted .. => false | _ => true))
        (~~~operand s w rhs) true).2, pc := s.pc+4} := by
  cases rhs <;> simp [Lower.exec_add, execAdd, State.write, State.writeX]

@[simp] theorem exec_add (s : State) (w : Width) (rd rn : Reg) (rhs : Operand) :
    exec (.addSub w false false rd rn rhs) s =
      {s.write w rd
        (s.read w rn (match rhs with | .shifted .. => false | _ => true) + operand s w rhs)
        (match rhs with | .shifted .. => false | _ => true) with pc := s.pc+4} := by
  cases rhs <;> simp [Lower.exec_add, execAdd]

@[simp] theorem exec_sub (s : State) (w : Width) (rd rn : Reg) (rhs : Operand) :
    exec (.addSub w true false rd rn rhs) s =
      {s.write w rd
        (s.read w rn (match rhs with | .shifted .. => false | _ => true) - operand s w rhs)
        (match rhs with | .shifted .. => false | _ => true) with pc := s.pc+4} := by
  cases rhs <;> simp [Lower.exec_add, execAdd]

@[simp] theorem pc_add (c : Context) (j d : Nat) :
    pc c j + BitVec.ofNat 64 (4*d) = pc c (j+d) := by
  simp [pc, ptr, Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

@[simp] theorem bytes_empty (m : Mem) (base : Addr) : bytes m base 0 = ByteArray.empty := rfl

@[simp] theorem bytes_get (m : Mem) (base : Addr) (n i : Nat) (hi : i < n) :
    (bytes m base n)[i]'(by simpa using hi) = UInt8.ofNat (m (ptr base i)).toNat := by
  change (Array.ofFn fun j : Fin n => UInt8.ofNat (m (ptr base j.val)).toNat)[i]'(by simpa using hi) = _
  simp only [Array.getElem_ofFn]

@[simp] theorem bytes_get_nat (m : Mem) (base : Addr) (n i : Nat) (hi : i < n) :
    ((bytes m base n)[i]'(by simpa using hi)).toNat = (m (ptr base i)).toNat := by
  rw [bytes_get m base n i hi]
  simp [UInt8.toNat_ofNat, Nat.mod_eq_of_lt (m (ptr base i)).isLt]

#print axioms Trace.segment
#print axioms sub_carry32
end Lz4W.Paths.E
