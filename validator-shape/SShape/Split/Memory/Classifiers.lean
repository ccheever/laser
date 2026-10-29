import SShape.Split.Memory.MacroData
import Validator.Lower.Conditions

-- @ref LLP 0002.003#34-producers — reduce the only bitwise classifier identity to a small checked byte domain and an unsigned high-value argument.
namespace SShape.Split.Memory.Classifiers
open Validator
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def letters (x : Addr) : Bool :=
  ((65#64).ule x && x.ule 90#64) || ((97#64).ule x && x.ule 122#64)

theorem byte_letters : ∀ x : BitVec 8,
    (((x.setWidth 64 ||| 32#64)-97#64).ule 25#64) = letters (x.setWidth 64) := by decide +kernel

theorem widen_byte (x : Addr) (small : x.toNat < 256) : (x.setWidth 8).setWidth 64 = x := by
  apply BitVec.eq_of_toNat_eq
  simp only [BitVec.toNat_setWidth]
  rw [Nat.mod_eq_of_lt small,Nat.mod_eq_of_lt x.isLt]

theorem folded_letters (x : Addr) : (((x ||| 32#64)-97#64).ule 25#64) = letters x := by
  by_cases small : x.toNat < 256
  · simpa only [widen_byte x small] using byte_letters (x.setWidth 8)
  · have ordered : (97#64).ule 122#64 = true := by decide
    have interval := ScalarLemmas.interval (x ||| 32#64) 97#64 122#64 ordered
    have monotone : x.toNat ≤ (x.toNat ||| 32) := Nat.left_le_or
    have result : ((97#64).ule (x ||| 32#64) && (x ||| 32#64).ule 122#64) = false := by
      apply Bool.eq_false_of_ne_true
      intro yes
      simp [Bool.and_eq_true,BitVec.ule_eq_decide] at yes
      omega
    have old : letters x = false := by
      unfold letters
      apply Bool.eq_false_of_ne_true
      intro yes
      simp [Bool.or_eq_true,Bool.and_eq_true,BitVec.ule_eq_decide] at yes
      rcases yes with upper | lower <;> omega
    have width : 122#64-97#64 = 25#64 := rfl
    rw [width] at interval
    rw [←interval,result,old]

theorem digits (x : Addr) : ((x-48#64).ule 9#64) = ((48#64).ule x && x.ule 57#64) := by
  have interval := ScalarLemmas.interval x 48#64 57#64 (by decide)
  exact interval.symm

theorem one_or (a b : Bool) :
    ((if a then 1#64 else 0#64) ||| (if b then 1#64 else 0#64)) = if a || b then 1#64 else 0#64 := by
  cases a <;> cases b <;> rfl

@[irreducible] def flags (a b : Addr) : Arm64.Flags := (Arm64.addWithCarry a (~~~b) true).2

def stackOperand : Arm64.Operand → Bool
  | .shifted .. => false
  | _ => true

theorem exec_sub (state : Arm64.State) (setFlags : Bool) (rd rn : Arm64.Reg) (rhs : Arm64.Operand) :
    Arm64.execAdd state .x64 true setFlags rd rn rhs =
      let a := state.read .x64 rn (stackOperand rhs)
      let b := Arm64.operand state .x64 rhs
      let t := state.write .x64 rd (a-b) (stackOperand rhs && !setFlags)
      if setFlags then {t with flags := flags a b} else t := by
  cases rhs <;> simp [Arm64.execAdd,Arm64.Width.bits,stackOperand,flags,Lower.sub_value]

theorem exec_add (state : Arm64.State) (rd rn : Arm64.Reg) (rhs : Arm64.Operand) :
    Arm64.execAdd state .x64 false false rd rn rhs =
      state.write .x64 rd (state.read .x64 rn (stackOperand rhs)+Arm64.operand state .x64 rhs) (stackOperand rhs) := by
  cases rhs <;> simp [Arm64.execAdd,Arm64.Width.bits,stackOperand,Lower.add_value]

theorem condition0 (a b : Addr) :
    Arm64.condition (flags a b) 0#4 = (a == b) := by
  simpa only [BitVec.ofNat_eq_ofNat,flags,Lower.condCode] using Lower.condition_sub .eq a b

theorem condition1 (a b : Addr) :
    Arm64.condition (flags a b) 1#4 = !(a == b) := by
  simpa only [BitVec.ofNat_eq_ofNat,flags,Lower.condCode,bne] using Lower.condition_sub .ne a b

theorem condition2 (a b : Addr) :
    Arm64.condition (flags a b) 2#4 = b.ule a := by
  simpa [flags,Arm64.condition,BitVec.ule_eq_decide,BitVec.le_def] using Lower.sub_carry a b

theorem condition3 (a b : Addr) :
    Arm64.condition (flags a b) 3#4 = !b.ule a := by
  rw [show Arm64.condition (flags a b) 3#4 =
    !Arm64.condition (flags a b) 2#4 by simp [Arm64.condition]]
  rw [condition2]

theorem condition9 (a b : Addr) :
    Arm64.condition (flags a b) 9#4 = a.ule b := by
  simpa only [BitVec.ofNat_eq_ofNat,flags,Lower.condCode,BitVec.ule_eq_decide,BitVec.le_def] using Lower.condition_sub .ls a b

theorem condition8 (a b : Addr) :
    Arm64.condition (flags a b) 8#4 = !a.ule b := by
  rw [show Arm64.condition (flags a b) 8#4 =
    !Arm64.condition (flags a b) 9#4 by simp [Arm64.condition]]
  rw [condition9]

theorem inverted_one (b : Bool) :
    (if !b then 0#64 else 1#64) = if b then 1#64 else 0#64 := by cases b <;> rfl

theorem one_xor_one (b : Bool) :
    ((if b then 1#64 else 0#64) ^^^ 1#64) = if b then 0#64 else 1#64 := by cases b <;> rfl

theorem prop_one_or (a b : Prop) [Decidable a] [Decidable b] :
    ((if a then 1#64 else 0#64) ||| (if b then 1#64 else 0#64)) = if a ∨ b then 1#64 else 0#64 := by
  by_cases ha : a <;> by_cases hb : b <;> simp [ha,hb]

end SShape.Split.Memory.Classifiers
