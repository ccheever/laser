import Lz4W.Statement
import Validator.Lower.Conditions
import Validator.Lower.Utf8LayerInstr

/-! [observed] Shared pointer subtraction and unsigned comparison flags.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — cursor distances require ordered offsets, and branches use the modeled flags.
-/
namespace Lz4W.Machine
open Validator Arm64
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def cmpFlags {n : Nat} (a b : BitVec n) : Flags := (addWithCarry a (~~~b) true).2

theorem cmpFlags_eq {n : Nat} (a b : BitVec n) :
    cmpFlags a b = (addWithCarry a (~~~b) true).2 := rfl

@[simp] theorem sub_result {n : Nat} (a b : BitVec n) :
    (addWithCarry a (~~~b) true).1 = a - b := by
  simp [addWithCarry, BitVec.setWidth_add, BitVec.setWidth_setWidth_of_le,
    BitVec.sub_eq_add_neg, BitVec.neg_eq_not_add, BitVec.add_assoc]

@[simp] theorem sub_zero {n : Nat} (a b : BitVec n) :
    (addWithCarry a (~~~b) true).2.z = (a == b) := by
  change ((addWithCarry a (~~~b) true).1 == 0) = _
  rw [sub_result]
  simp [BEq.beq, BitVec.sub_eq_iff_eq_add]

@[simp] theorem sub_carry64 (a b : Addr) :
    (addWithCarry a (~~~b) true).2.c = decide (b ≤ a) := Lower.sub_carry a b

@[simp] theorem sub_carry32 (a b : BitVec 32) :
    (addWithCarry a (~~~b) true).2.c = decide (b ≤ a) := Lower.Utf8Layer.sub_carry32 a b

@[simp] theorem condition_eq_sub {n : Nat} (a b : BitVec n) :
    condition (addWithCarry a (~~~b) true).2 0 = (a == b) := sub_zero a b

@[simp] theorem condition_hs (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 2 = decide (b.toNat ≤ a.toNat) := by
  simp [cmpFlags, condition, BitVec.le_def]

@[simp] theorem condition_lo (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 3 = decide (a.toNat < b.toNat) := by
  simpa [cmpFlags, Lower.condCode, BitVec.lt_def] using Lower.condition_sub .lo a b

@[simp] theorem condition_ls (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 9 = decide (a.toNat ≤ b.toNat) := by
  simpa [cmpFlags, Lower.condCode, BitVec.le_def] using Lower.condition_sub .ls a b

@[simp] theorem condition_hi (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 8 = decide (b.toNat < a.toNat) := by
  have hc : condition (addWithCarry a (~~~b) true).2 8 = !condition (addWithCarry a (~~~b) true).2 9 := by
    simp [condition]
  rw [hc, condition_ls]
  apply Bool.eq_iff_iff.mpr
  simp only [Bool.not_eq_true', decide_eq_true_eq, decide_eq_false_iff_not]
  omega

@[simp] theorem condition_lo32 (a b : BitVec 32) :
    condition (addWithCarry a (~~~b) true).2 3 = decide (a.toNat < b.toNat) := by
  simpa [cmpFlags, Lower.Utf8Layout.cc, BitVec.lt_def] using Lower.Utf8Layer.condition_sub32 .lo a b

@[simp] theorem condition_hs32 (a b : BitVec 32) :
    condition (addWithCarry a (~~~b) true).2 2 = decide (b.toNat ≤ a.toNat) := by
  simp [cmpFlags, condition, BitVec.le_def]

@[simp] theorem cmp_z {n : Nat} (a b : BitVec n) :
    (cmpFlags a b).z = (a == b) := sub_zero a b

@[simp] theorem cmp_eq {n : Nat} (a b : BitVec n) :
    condition (cmpFlags a b) (0#4) = (a == b) := condition_eq_sub a b

@[simp] theorem cmp_hs (a b : Addr) :
    condition (cmpFlags a b) (2#4) = decide (b.toNat ≤ a.toNat) := condition_hs a b

@[simp] theorem cmp_lo (a b : Addr) :
    condition (cmpFlags a b) (3#4) = decide (a.toNat < b.toNat) := condition_lo a b

@[simp] theorem cmp_ls (a b : Addr) :
    condition (cmpFlags a b) (9#4) = decide (a.toNat ≤ b.toNat) := condition_ls a b

@[simp] theorem cmp_hi (a b : Addr) :
    condition (cmpFlags a b) (8#4) = decide (b.toNat < a.toNat) := condition_hi a b

@[simp] theorem cmp_lo32 (a b : BitVec 32) :
    condition (cmpFlags a b) (3#4) = decide (a.toNat < b.toNat) := condition_lo32 a b

@[simp] theorem cmp_hs32 (a b : BitVec 32) :
    condition (cmpFlags a b) (2#4) = decide (b.toNat ≤ a.toNat) := condition_hs32 a b

@[simp] theorem condition_zero (f : Flags) : condition f 0 = f.z := rfl
@[simp] theorem condition_one (f : Flags) : condition f 1 = !f.z := rfl
@[simp] theorem condition_two (f : Flags) : condition f 2 = f.c := rfl
@[simp] theorem condition_three (f : Flags) : condition f 3 = !f.c := rfl
@[simp] theorem condition_eight (f : Flags) : condition f 8 = (f.c && !f.z) := rfl
@[simp] theorem condition_nine (f : Flags) : condition f 9 = !(f.c && !f.z) := rfl

/-- [observed] Ordered offsets cancel even when the pointers wrap. -/
theorem ptr_sub_ptr (a : Addr) (i j : Nat) (h : j ≤ i) :
    ptr a i - ptr a j = BitVec.ofNat 64 (i-j) := by
  apply BitVec.sub_eq_iff_eq_add.mpr
  calc
    ptr a i = ptr a ((i-j)+j) := by rw [Nat.sub_add_cancel h]
    _ = BitVec.ofNat 64 (i-j) + ptr a j := by
      simp only [ptr, BitVec.ofNat_add, ← BitVec.add_assoc]
      rw [BitVec.add_comm a (BitVec.ofNat 64 (i-j))]

theorem ptr_sub (a : Addr) (i j : Nat) (h : j ≤ i) :
    ptr a i - BitVec.ofNat 64 j = ptr a (i-j) := by
  apply BitVec.sub_eq_iff_eq_add.mpr
  simp only [ptr, BitVec.add_assoc, ← BitVec.ofNat_add, Nat.sub_add_cancel h]

@[simp] theorem ptr_sub_base (dst : Addr) (n : Nat) : ptr dst n - dst = BitVec.ofNat 64 n := by
  simp [ptr, BitVec.add_comm dst, BitVec.add_sub_cancel]

theorem ofNat_sub (a b : Nat) (h : b ≤ a) :
    BitVec.ofNat 64 a - BitVec.ofNat 64 b = BitVec.ofNat 64 (a-b) := by
  apply (BitVec.sub_eq_iff_eq_add).mpr
  rw [← BitVec.ofNat_add]
  congr 1
  omega

end Lz4W.Machine
