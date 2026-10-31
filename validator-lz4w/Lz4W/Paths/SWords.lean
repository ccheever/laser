import Lz4W.Paths.SInstructions

/-! [observed] Local execution and scalar helpers for slice S.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — exact words of the measured image.
-/
namespace Lz4W.Paths.S
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

def execWords : List Nat → State → State
  | [], s => s
  | j::js, s => execWords js (exec (instr j) s)

def WordsSafe (c : Context) : List Nat → State → Prop
  | [], _ => True
  | j::js, s => j < 250 ∧ s.pc = pc c j ∧ AccessSafe c.args (instr j) s ∧
      WordsSafe c js (exec (instr j) s)

theorem words_segment (c : Context) (js : List Nat) (s : State)
    (hp : Placed c.base s.mem) (hs : WordsSafe c js s) :
    Segment c s (execWords js s) js.length := by
  induction js generalizing s with
  | nil => exact segment_refl c s
  | cons j js ih =>
    obtain ⟨hj,hpc,ha,rest⟩ := hs
    have first := segment_step_at c s hp j (instr j) (instr_spec j hj) hpc ha
    have hp' := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp first.frame
    simpa only [execWords, List.length_cons, Nat.add_comm 1] using
      segment_trans c s (exec (instr j) s) (execWords js (exec (instr j) s)) 1 js.length
        first (ih _ hp' rest)

@[simp] theorem execWords_append (xs ys : List Nat) (s : State) :
    execWords (xs++ys) s = execWords ys (execWords xs s) := by
  induction xs generalizing s <;> simp_all [execWords]

@[simp] theorem pc_next (c : Context) (j : Nat) : pc c j + 4 = pc c (j+1) := by
  simp [pc, ptr, Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

theorem ptr_sub (dst : Addr) (n off : Nat) (h : off ≤ n) (_hb : off < 2^64) :
    ptr dst n - BitVec.ofNat 64 off = ptr dst (n-off) := by
  apply (BitVec.sub_eq_iff_eq_add).mpr
  simp only [ptr, BitVec.add_assoc, ← BitVec.ofNat_add, Nat.sub_add_cancel h]

@[simp] theorem ptr_sub_base (dst : Addr) (n : Nat) : ptr dst n - dst = BitVec.ofNat 64 n := by
  simp [ptr, BitVec.add_comm dst, BitVec.add_sub_cancel]

@[simp] theorem mask15 (n : Nat) : BitVec.ofNat 64 n &&& 15 = BitVec.ofNat 64 (n%16) := by
  change BitVec.ofNat 64 n &&& BitVec.ofNat 64 15 = _
  rw [← BitVec.ofNat_and]
  congr 1
  exact Nat.and_two_pow_sub_one_eq_mod n 4

/-- [observed] The two flag bits used by unsigned branches are width generic. -/
theorem sub_z {n : Nat} (a b : BitVec n) : (addWithCarry a (~~~b) true).2.z = (a == b) := by
  have val : (addWithCarry a (~~~b) true).1 = a - b := by
    simp [addWithCarry, BitVec.setWidth_add, BitVec.setWidth_setWidth_of_le,
      BitVec.sub_eq_add_neg, BitVec.neg_eq_not_add, BitVec.add_assoc]
  change ((addWithCarry a (~~~b) true).1 == 0) = _
  rw [val]
  simp [BEq.beq, BitVec.sub_eq_iff_eq_add]

theorem sub_c32 (a b : BitVec 32) :
    (addWithCarry a (~~~b) true).2.c = decide (b ≤ a) := by
  have ha := a.isLt
  have hb := b.isLt
  let wide := a.setWidth 33 + (~~~b).setWidth 33 + (1#33)
  have he : wide.toNat = a.toNat + (2^32-1-b.toNat) + 1 := by
    simp only [wide, BitVec.toNat_add, BitVec.toNat_setWidth, BitVec.toNat_not,
      BitVec.toNat_ofNat]
    omega
  change wide.toNat.testBit 32 = _
  rw [he, Nat.testBit_eq_decide_div_mod_eq]
  simp only [BitVec.le_def]
  congr 1
  apply propext
  omega

end Lz4W.Paths.S
