import Lz4W.Machine
import Validator.Lower.Conditions

/-! [inferred] Local scalar and straight-path helpers for slice O; candidates
for hoisting into Machine after the independent lanes join.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — actual scalar paths and exact-buffer offset loads.
-/
namespace Lz4W.Paths.O
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def cmpFlags {n : Nat} (a b : BitVec n) : Flags := (addWithCarry a (~~~b) true).2

@[simp] theorem sub_result {n : Nat} (a b : BitVec n) :
    (addWithCarry a (~~~b) true).1 = a - b := by
  simp [addWithCarry, BitVec.setWidth_add, BitVec.setWidth_setWidth_of_le,
    BitVec.sub_eq_add_neg, BitVec.neg_eq_not_add, BitVec.add_assoc]

@[simp] theorem cmp_eq {n : Nat} (a b : BitVec n) :
    condition (cmpFlags a b) (0#4) = (a == b) := by
  change ((addWithCarry a (~~~b) true).1 == 0) = _
  rw [sub_result]
  simp [BEq.beq, BitVec.sub_eq_iff_eq_add]

@[simp] theorem cmp_z {n : Nat} (a b : BitVec n) :
    (cmpFlags a b).z = (a == b) := by
  exact cmp_eq a b

@[simp] theorem cmp_lo (a b : Addr) :
    condition (cmpFlags a b) (3#4) = decide (a.toNat < b.toNat) := by
  simpa [cmpFlags, Lower.condCode, BitVec.lt_def] using Lower.condition_sub .lo a b

@[simp] theorem cmp_ls (a b : Addr) :
    condition (cmpFlags a b) (9#4) = decide (a.toNat ≤ b.toNat) := by
  simpa [cmpFlags, Lower.condCode, BitVec.le_def] using Lower.condition_sub .ls a b

@[simp] theorem cmp_hi (a b : Addr) :
    condition (cmpFlags a b) (8#4) = decide (b.toNat < a.toNat) := by
  have h := cmp_ls a b
  have hc : condition (cmpFlags a b) (8#4) = !condition (cmpFlags a b) (9#4) := by
    simp [condition]
  rw [hc, h]
  apply Bool.eq_iff_iff.mpr
  simp only [Bool.not_eq_true', decide_eq_true_eq, decide_eq_false_iff_not]
  omega

@[simp] theorem exec_sub (s : State) (d r m : Reg) :
    exec (.addSub .x64 true false d r (.shifted m .lsl 0)) s =
      {s.writeX d (s.readX r - s.readX m) with pc := s.pc + 4} := by
  rw [Lower.exec_add]
  simp [execAdd, State.read, State.write, operand, shift, Width.bits]

@[simp] theorem exec_cmp (s : State) (r m : Reg) :
    exec (.addSub .x64 true true 31 r (.shifted m .lsl 0)) s =
      {s with pc := s.pc + 4, flags := cmpFlags (s.readX r) (s.readX m)} := by
  rw [Lower.exec_add]
  simp [execAdd, State.read, State.write, operand, shift, Width.bits,
    State.writeX, cmpFlags]

@[simp] theorem exec_cmpi (s : State) (r : Reg) (v : Addr) (hr : r.toNat < 31) :
    exec (.addSub .x64 true true 31 r (.imm v)) s =
      {s with pc := s.pc + 4, flags := cmpFlags (s.readX r) v} := by
  rw [Lower.exec_add]
  simp [execAdd, State.read, State.write, operand, Width.bits,
    State.writeX, State.readX, hr, cmpFlags]

@[simp] theorem exec_cmp32i (s : State) (r : Reg) (v : Addr) (hr : r.toNat < 31) :
    exec (.addSub .w32 true true 31 r (.imm v)) s =
      {s with pc := s.pc + 4, flags := cmpFlags ((s.readX r).setWidth 32) (v.setWidth 32)} := by
  rw [Lower.exec_add]
  simp [execAdd, State.read, State.write, operand, Width.bits,
    State.writeX, State.readX, hr, cmpFlags]

abbrev Word := Nat × Instr

def execute : List Word → State → State
  | [], s => s
  | (_, i) :: rest, s => execute rest (exec i s)

def listed (path : List Word) : Prop :=
  ∀ p ∈ path, Image.instructions[p.1]? = some p.2

def checked (c : Context) : List Word → State → Prop
  | [], _ => True
  | (j, i) :: rest, s =>
    s.pc = pc c j ∧ AccessSafe c.args i s ∧ checked c rest (exec i s)

theorem segment_of_checked (c : Context) (path : List Word) (s : State)
    (hi : listed path) (hp : Placed c.base s.mem) (hc : checked c path s) :
    Segment c s (execute path s) path.length := by
  induction path generalizing s with
  | nil => exact segment_refl c s
  | cons p rest ih =>
    rcases p with ⟨j,i⟩
    rcases hc with ⟨hpc,ha,hrest⟩
    have first := segment_step_at c s hp j i (hi (j,i) (by simp)) hpc ha
    have placed := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp first.frame
    have tail := ih _ (fun p h => hi p (by simp [h])) placed hrest
    simpa [execute, Nat.add_comm] using segment_trans c s (exec i s) _ 1 rest.length first tail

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

end Lz4W.Paths.O
