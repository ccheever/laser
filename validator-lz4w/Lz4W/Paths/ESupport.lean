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

@[simp] theorem sub_result {n : Nat} (a b : BitVec n) :
    (addWithCarry a (~~~b) true).1 = a - b := by
  simp [addWithCarry, BitVec.setWidth_add, BitVec.setWidth_setWidth_of_le,
    BitVec.sub_eq_add_neg, BitVec.neg_eq_not_add, BitVec.add_assoc]

@[simp] theorem sub_zero {n : Nat} (a b : BitVec n) :
    (addWithCarry a (~~~b) true).2.z = (a == b) := by
  change ((addWithCarry a (~~~b) true).1 == 0) = _
  rw [sub_result]
  simp [BEq.beq, BitVec.sub_eq_iff_eq_add]

@[simp] theorem sub_carry64 (a b : BitVec 64) :
    (addWithCarry a (~~~b) true).2.c = decide (b ≤ a) := Lower.sub_carry a b

@[simp] theorem sub_carry32 (a b : BitVec 32) :
    (addWithCarry a (~~~b) true).2.c = decide (b ≤ a) := by
  have ha := a.isLt
  have hb := b.isLt
  let wide := a.setWidth 33 + (~~~b).setWidth 33 + (1#33)
  have he : wide.toNat = a.toNat + (2^32-1-b.toNat) + 1 := by
    simp only [wide, BitVec.toNat_add, BitVec.toNat_setWidth,
      BitVec.toNat_not, BitVec.toNat_ofNat]
    omega
  change wide.getLsbD 32 = _
  change wide.toNat.testBit 32 = _
  rw [he, Nat.testBit_eq_decide_div_mod_eq]
  simp only [BitVec.le_def]
  congr 1
  apply propext
  omega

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

/-- [observed] A finite trace records the fetched index and the access proof at every step. -/
inductive Trace (c : Context) : State → State → Nat → Prop where
  | nil (s) : Trace c s s 0
  | cons (s t u : State) (k j : Nat) (i : Instr)
      (word : Image.instructions[j]? = some i)
      (location : s.pc = pc c j) (access : AccessSafe c.args i s)
      (next : exec i s = t) (rest : Trace c t u k) : Trace c s u (k+1)

theorem Trace.segment {c : Context} {s t : State} {k : Nat}
    (h : Trace c s t k) (image : Placed c.base s.mem) : Segment c s t k := by
  induction h with
  | nil s => exact segment_refl c s
  | cons s t u k j i hi hp ha he hr ih =>
    subst t
    have first := segment_step_at c s image j i hi hp ha
    have nextImage := placed_of_frame c.contract.imageNoWrap
      c.contract.outputImageDisjoint image first.frame
    simpa only [Nat.add_comm] using segment_trans c s (exec i s) u 1 k first (ih nextImage)

@[simp] theorem pc_add (c : Context) (j d : Nat) :
    pc c j + BitVec.ofNat 64 (4*d) = pc c (j+d) := by
  simp [pc, ptr, Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

@[simp] theorem bytes_empty (m : Mem) (base : Addr) : bytes m base 0 = ByteArray.empty := rfl

@[simp] theorem condition_eq (f : Flags) : condition f 0 = f.z := rfl
@[simp] theorem condition_ne (f : Flags) : condition f 1 = !f.z := rfl
@[simp] theorem condition_hs (f : Flags) : condition f 2 = f.c := rfl
@[simp] theorem condition_lo (f : Flags) : condition f 3 = !f.c := rfl
@[simp] theorem condition_hi (f : Flags) : condition f 8 = (f.c && !f.z) := rfl
@[simp] theorem condition_ls (f : Flags) : condition f 9 = !(f.c && !f.z) := rfl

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
