import Lz4W.Paths.WPeriodic
import Validator.Lower.Utf8LayerInstr

/-! [inferred] Local scalar and sequential Q-transfer helpers, suitable for
later hoisting into Machine after the slice join.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — execute the frozen wide loop.
-/
namespace Lz4W.Paths.W
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem exec_sub (s : State) (rd rn rm : Reg) :
    exec (.addSub .x64 true false rd rn (.shifted rm .lsl 0)) s =
      {s.writeX rd (s.readX rn - s.readX rm) with pc := s.pc + 4} := by
  rw [Lower.exec_add]
  simp [execAdd, State.read, State.write, Width.bits, Lower.sub_value, operand, shift]

theorem exec_add (s : State) (rd rn rm : Reg) :
    exec (.addSub .x64 false false rd rn (.shifted rm .lsl 0)) s =
      {s.writeX rd (s.readX rn + s.readX rm) with pc := s.pc + 4} := by
  rw [Lower.exec_add]
  simp [execAdd, State.read, State.write, Width.bits, Lower.add_value, operand, shift]

theorem exec_cmp (s : State) (w : Width) (rn : Reg) (rhs : Operand) :
    exec (.addSub w true true 31 rn rhs) s =
      {s with flags := (addWithCarry (s.read w rn (match rhs with | .shifted .. => false | _ => true))
        (~~~operand s w rhs) true).2, pc := s.pc + 4} := by
  rw [Lower.exec_add]
  cases rhs <;> simp [execAdd, State.write, State.writeX]

theorem condition_hi (a b : BitVec 64) :
    condition (addWithCarry a (~~~b) true).2 8 = decide (b.toNat < a.toNat) := by
  change ((addWithCarry a (~~~b) true).2.c && !(addWithCarry a (~~~b) true).2.z) = _
  rw [Lower.sub_carry, Lower.sub_zero]
  apply Bool.eq_iff_iff.mpr
  simp only [Bool.and_eq_true, Bool.not_eq_true', decide_eq_true_eq,
    beq_eq_false_iff_ne, BitVec.le_def]
  simp only [ne_eq, ← BitVec.toNat_inj]
  omega

theorem condition_lo (a b : BitVec 64) :
    condition (addWithCarry a (~~~b) true).2 3 = decide (a.toNat < b.toNat) := by
  simpa [Lower.condCode, BitVec.lt_def] using Lower.condition_sub .lo a b

theorem condition_lo32 (a b : BitVec 32) :
    condition (addWithCarry a (~~~b) true).2 3 = decide (a.toNat < b.toNat) := by
  simpa [Lower.Utf8Layout.cc, BitVec.lt_def] using Lower.Utf8Layer.condition_sub32 .lo a b

def code : Nat → Instr
  | 136 => .addSub .x64 true false 12 3 (.shifted 2 .lsl 0)
  | 137 => .addSub .x64 true true 31 7 (.shifted 12 .lsl 0)
  | 138 => .branchCond 8 384
  | 139 => .addSub .x64 false false 10 2 (.shifted 7 .lsl 0)
  | 140 => .addSub .x64 true false 12 12 (.shifted 7 .lsl 0)
  | 141 => .addSub .x64 true true 31 12 (.imm 32)
  | 142 => .branchCond 3 252
  | 143 => .addSub .w32 true true 31 8 (.imm 16)
  | 144 => .branchCond 3 32
  | 145 => .memory true .q 0 9 (.post 16)
  | 146 => .memory false .q 0 2 (.post 16)
  | 147 => .memory true .q 1 9 (.post 16)
  | 148 => .memory false .q 1 2 (.post 16)
  | 149 => .addSub .x64 true true 31 2 (.shifted 10 .lsl 0)
  | 150 => .branchCond 3 (-20)
  | 151 => .branch false 320
  | 231 => .logical .x64 .orr false 2 31 (.shifted 10 .lsl 0)
  | 232 => .addSub .x64 true true 31 0 (.shifted 1 .lsl 0)
  | 233 => .branchCond 3 (-856)
  | _ => .branchReg 30 true

def words : List Nat := [136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,231,232,233]

theorem code_word (j : Nat) (hj : j ∈ words) : Image.instructions[j]? = some (code j) := by
  simp only [words, List.mem_cons, List.not_mem_nil, or_false] at hj
  rcases hj with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
    rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> decide

def execAt (j : Nat) (s : State) : State := exec (code j) s

def execs : List Nat → State → State
  | [], s => s
  | j :: js, s => execs js (execAt j s)

def Trace (c : Context) : List Nat → State → Prop
  | [], _ => True
  | j :: js, s => j ∈ words ∧ s.pc = pc c j ∧ AccessSafe c.args (code j) s ∧ Trace c js (execAt j s)

theorem trace_segment (c : Context) (js : List Nat) (s : State)
    (hp : Placed c.base s.mem) (h : Trace c js s) :
    Segment c s (execs js s) js.length := by
  induction js generalizing s with
  | nil => exact segment_refl c s
  | cons j js ih =>
    obtain ⟨hw, hpc, ha, ht⟩ := h
    have first := segment_step_at c s hp j (code j) (code_word j hw) hpc ha
    have second := ih (execAt j s)
      (placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp first.frame) ht
    simpa only [execs, List.length_cons, Nat.add_comm] using
      segment_trans c s (execAt j s) (execs js (execAt j s)) 1 js.length first second

@[simp] theorem at136 (s : State) : execAt 136 s =
    {s.writeX 12 (s.x 3 - s.x 2) with pc := s.pc + 4} := by
  simp only [execAt, code]
  rw [exec_sub]
  simp [State.readX]
@[simp] theorem at137 (s : State) : execAt 137 s =
    {s with flags := (addWithCarry (s.x 7) (~~~s.x 12) true).2, pc := s.pc + 4} := by
  simp only [execAt, code]
  rw [exec_cmp]
  simp [State.read, State.readX, Width.bits, operand, shift]
@[simp] theorem at138 (s : State) : execAt 138 s =
    {s with pc := if condition s.flags 8 then s.pc + 384 else s.pc + 4} := rfl
@[simp] theorem at139 (s : State) : execAt 139 s =
    {s.writeX 10 (s.x 2 + s.x 7) with pc := s.pc + 4} := by
  simp only [execAt, code]
  rw [exec_add]
  simp [State.readX]
@[simp] theorem at140 (s : State) : execAt 140 s =
    {s.writeX 12 (s.x 12 - s.x 7) with pc := s.pc + 4} := by
  simp only [execAt, code]
  rw [exec_sub]
  simp [State.readX]
@[simp] theorem at141 (s : State) : execAt 141 s =
    {s with flags := (addWithCarry (s.x 12) (~~~32) true).2, pc := s.pc + 4} := by
  simp only [execAt, code]
  rw [exec_cmp]
  simp [State.read, State.readX, Width.bits, operand]
@[simp] theorem at142 (s : State) : execAt 142 s =
    {s with pc := if condition s.flags 3 then s.pc + 252 else s.pc + 4} := rfl
@[simp] theorem at143 (s : State) : execAt 143 s =
    {s with flags := (addWithCarry ((s.x 8).setWidth 32) (~~~16) true).2, pc := s.pc + 4} := by
  simp only [execAt, code]
  rw [exec_cmp]
  simp [State.read, State.readX, Width.bits, operand]
@[simp] theorem at144 (s : State) : execAt 144 s =
    {s with pc := if condition s.flags 3 then s.pc + 32 else s.pc + 4} := rfl
@[simp] theorem at149 (s : State) : execAt 149 s =
    {s with flags := (addWithCarry (s.x 2) (~~~s.x 10) true).2, pc := s.pc + 4} := by
  simp only [execAt, code]
  rw [exec_cmp]
  simp [State.read, State.readX, Width.bits, operand, shift]
@[simp] theorem at150 (s : State) : execAt 150 s =
    {s with pc := if condition s.flags 3 then s.pc - 20 else s.pc + 4} := by
  simp [execAt, code, Lower.exec_branchCond, BitVec.sub_eq_add_neg]
@[simp] theorem at151 (s : State) : execAt 151 s = {s with pc := s.pc + 320} := rfl
@[simp] theorem at231 (s : State) : execAt 231 s =
    {s.writeX 2 (s.x 10) with pc := s.pc + 4} := by
  simp [execAt, code, execLogical, State.read, State.readX, State.write, Width.bits, operand, shift]
@[simp] theorem at232 (s : State) : execAt 232 s =
    {s with flags := (addWithCarry (s.x 0) (~~~s.x 1) true).2, pc := s.pc + 4} := by
  simp only [execAt, code]
  rw [exec_cmp]
  simp [State.read, State.readX, Width.bits, operand, shift]
@[simp] theorem at233 (s : State) : execAt 233 s =
    {s with pc := if condition s.flags 3 then s.pc - 856 else s.pc + 4} := by
  simp [execAt, code, Lower.exec_branchCond, BitVec.sub_eq_add_neg]

def qcopy (rt : Reg) (s : State) : State :=
  exec (.memory false .q rt 2 (.post 16)) (exec (.memory true .q rt 9 (.post 16)) s)

theorem qcopy_mem (rt : Reg) (s : State) :
    (qcopy rt s).mem = s.mem.writeLE (s.x 2) 16 (s.mem.readLE (s.x 9) 16) := by
  simp [qcopy, address_post, State.readX, State.readV, Size.bytes,
    execMemory, writeback, State.writeX, State.writeV]

theorem qcopy_x (rt : Reg) (s : State) (r : Fin 31) :
    (qcopy rt s).x r = if r.val = 2 then s.x 2 + 16 else if r.val = 9 then s.x 9 + 16 else s.x r := by
  simp [qcopy, execMemory, address_post, writeback, State.writeX,
    State.writeV, State.readX]

theorem qcopy_pc (rt : Reg) (s : State) : (qcopy rt s).pc = s.pc + 8 := by
  simp [qcopy, BitVec.add_assoc]

theorem qcopy_segment (c : Context) (s : State) (hp : Placed c.base s.mem)
    (j : Nat) (rt : Reg)
    (hl : Image.instructions[j]? = some (.memory true .q rt 9 (.post 16)))
    (hs : Image.instructions[j+1]? = some (.memory false .q rt 2 (.post 16)))
    (hpc : s.pc = pc c j) (src dst : Nat)
    (hsrc : s.x 9 = ptr c.args.dst src) (hdst : s.x 2 = ptr c.args.dst dst)
    (bsrc : src + 16 ≤ c.args.cap) (bdst : dst + 16 ≤ c.args.cap) :
    Segment c s (qcopy rt s) 2 := by
  let u := exec (.memory true .q rt 9 (.post 16)) s
  have first := segment_step_at c s hp j _ hl hpc
    (access_memory_dst c.args s true .q rt 9 (.post 16) src
      (by simpa [State.readX] using hsrc) c.contract.dstNoWrap bsrc)
  have umem : u.mem = s.mem := load_memory s .q rt 9 (.post 16)
  have ux2 : u.x 2 = s.x 2 := by
    simp [u, execMemory, address_post, writeback, State.writeX, State.writeV]
  have upc : u.pc = pc c (j+1) := by
    change s.pc+4 = _
    rw [hpc]
    simp [pc, ptr, Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]
  have second := segment_step_at c u (umem ▸ hp) (j+1) _ hs upc
    (access_memory_dst c.args u false .q rt 2 (.post 16) dst
      (by simpa [State.readX, ux2] using hdst) c.contract.dstNoWrap bdst)
  exact segment_trans c s u (qcopy rt s) 1 1 first second

theorem qcopy_periodic (history : ByteArray) (distance done : Nat)
    (s : State) (base : Addr) (rt : Reg)
    (hd : 16 ≤ distance) (hh : distance ≤ history.size)
    (hn : history.size + done + 16 < 2^64)
    (h2 : s.x 2 = ptr base (history.size + done))
    (h9 : s.x 9 = ptr base (history.size + done - distance))
    (hb : bytes s.mem base (history.size + done) = output history distance done) :
    bytes (qcopy rt s).mem base (history.size + done + 16) = output history distance (done+16) := by
  rw [qcopy_mem, h2, h9]
  exact writeLE_periodic history distance done 16 s.mem base (by omega) hh hd hn hb


theorem ofNat_sub (a b : Nat) (h : b ≤ a) :
    BitVec.ofNat 64 a - BitVec.ofNat 64 b = BitVec.ofNat 64 (a-b) := by
  apply (BitVec.sub_eq_iff_eq_add).mpr
  rw [← BitVec.ofNat_add]
  congr 1
  omega

theorem ptr_sub (base : Addr) (a b : Nat) (h : b ≤ a) :
    ptr base a - ptr base b = BitVec.ofNat 64 (a-b) := by
  apply (BitVec.sub_eq_iff_eq_add).mpr
  simp only [ptr, ← BitVec.add_assoc]
  rw [BitVec.add_comm (BitVec.ofNat 64 (a-b)) base, BitVec.add_assoc, ← BitVec.ofNat_add]
  congr 2
  omega

end Lz4W.Paths.W
