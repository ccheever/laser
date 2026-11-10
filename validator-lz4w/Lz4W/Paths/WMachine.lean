import Lz4W.Paths.WPeriodic
import Validator.Lower.Utf8LayerInstr

-- @ref LLP 0010.002#2-choices — reuse Image.decoded_eq without changing statements.

/-! [observed] Scalar and sequential Q-transfer equations for the wide loop.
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
  rw [Image.lookup_eq]
  simp only [words, List.mem_cons, List.not_mem_nil, or_false] at hj
  rcases hj with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
    rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl

abbrev execs := Machine.execWords code

abbrev Trace (c : Context) :=
  Machine.WordsSafe code (fun j s => j ∈ words ∧ s.pc = pc c j ∧ AccessSafe c.args (code j) s)

theorem trace_segment (c : Context) (js : List Nat) (s : State)
    (hp : Placed c.base s.mem) (h : Trace c js s) :
    Segment c s (execs js s) js.length :=
  Machine.words_segment code id _ c js s
    (fun j _ _ hj => ⟨code_word j hj.1, hj.2.1, hj.2.2⟩) hp h

@[simp] theorem at136 (s : State) : exec (code 136) s =
    {s.writeX 12 (s.x 3 - s.x 2) with pc := s.pc + 4} := by
  simp only [code]
  rw [exec_sub]
  simp [State.readX]
@[simp] theorem at137 (s : State) : exec (code 137) s =
    {s with flags := (addWithCarry (s.x 7) (~~~s.x 12) true).2, pc := s.pc + 4} := by
  simp only [code]
  rw [exec_cmp]
  simp [State.read, State.readX, Width.bits, operand, shift]
@[simp] theorem at138 (s : State) : exec (code 138) s =
    {s with pc := if condition s.flags 8 then s.pc + 384 else s.pc + 4} := rfl
@[simp] theorem at139 (s : State) : exec (code 139) s =
    {s.writeX 10 (s.x 2 + s.x 7) with pc := s.pc + 4} := by
  simp only [code]
  rw [exec_add]
  simp [State.readX]
@[simp] theorem at140 (s : State) : exec (code 140) s =
    {s.writeX 12 (s.x 12 - s.x 7) with pc := s.pc + 4} := by
  simp only [code]
  rw [exec_sub]
  simp [State.readX]
@[simp] theorem at141 (s : State) : exec (code 141) s =
    {s with flags := (addWithCarry (s.x 12) (~~~32) true).2, pc := s.pc + 4} := by
  simp only [code]
  rw [exec_cmp]
  simp [State.read, State.readX, Width.bits, operand]
@[simp] theorem at142 (s : State) : exec (code 142) s =
    {s with pc := if condition s.flags 3 then s.pc + 252 else s.pc + 4} := rfl
@[simp] theorem at143 (s : State) : exec (code 143) s =
    {s with flags := (addWithCarry ((s.x 8).setWidth 32) (~~~16) true).2, pc := s.pc + 4} := by
  simp only [code]
  rw [exec_cmp]
  simp [State.read, State.readX, Width.bits, operand]
@[simp] theorem at144 (s : State) : exec (code 144) s =
    {s with pc := if condition s.flags 3 then s.pc + 32 else s.pc + 4} := rfl
@[simp] theorem at149 (s : State) : exec (code 149) s =
    {s with flags := (addWithCarry (s.x 2) (~~~s.x 10) true).2, pc := s.pc + 4} := by
  simp only [code]
  rw [exec_cmp]
  simp [State.read, State.readX, Width.bits, operand, shift]
@[simp] theorem at150 (s : State) : exec (code 150) s =
    {s with pc := if condition s.flags 3 then s.pc - 20 else s.pc + 4} := by
  simp [code, Lower.exec_branchCond, BitVec.sub_eq_add_neg]
@[simp] theorem at151 (s : State) : exec (code 151) s = {s with pc := s.pc + 320} := rfl
@[simp] theorem at231 (s : State) : exec (code 231) s =
    {s.writeX 2 (s.x 10) with pc := s.pc + 4} := by
  simp [code, execLogical, State.read, State.readX, State.write, Width.bits, operand, shift]
@[simp] theorem at232 (s : State) : exec (code 232) s =
    {s with flags := (addWithCarry (s.x 0) (~~~s.x 1) true).2, pc := s.pc + 4} := by
  simp only [code]
  rw [exec_cmp]
  simp [State.read, State.readX, Width.bits, operand, shift]
@[simp] theorem at233 (s : State) : exec (code 233) s =
    {s with pc := if condition s.flags 3 then s.pc - 856 else s.pc + 4} := by
  simp [code, Lower.exec_branchCond, BitVec.sub_eq_add_neg]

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


end Lz4W.Paths.W
