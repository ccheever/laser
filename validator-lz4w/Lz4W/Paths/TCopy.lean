import Lz4W.Paths.TMachine

/-! [inferred] The three exact copy widths share one initialized-prefix argument.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — sequential periodic transfers.
-/
namespace Lz4W.Paths.T
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

abbrev transferReg (size : Size) : Reg := if size = .q then 0 else 12
abbrev transferLoad (size : Size) : Instr :=
  .memory true size (transferReg size) 9 (.post (BitVec.ofNat 64 size.bytes))
abbrev transferStore (size : Size) : Instr :=
  .memory false size (transferReg size) 2 (.post (BitVec.ofNat 64 size.bytes))
def transfer (size : Size) (s : State) : State := exec (transferStore size) (exec (transferLoad size) s)

@[simp] theorem transfer_x2 (size : Size) (s : State) :
    (transfer size s).x 2 = s.x 2 + BitVec.ofNat 64 size.bytes := by
  cases size <;> simp [transfer, transferStore, transferLoad, transferReg,
    exec_memory_eq, execMemory, address, writeback, State.writeX, State.writeV,
    State.readX, Size.bytes]

@[simp] theorem transfer_x9 (size : Size) (s : State) :
    (transfer size s).x 9 = s.x 9 + BitVec.ofNat 64 size.bytes := by
  cases size <;> simp [transfer, transferStore, transferLoad, transferReg,
    exec_memory_eq, execMemory, address, writeback, State.writeX, State.writeV,
    State.readX, Size.bytes]
  all_goals rfl

@[simp] theorem transfer_other (size : Size) (s : State) (r : Fin 31)
    (h2 : r ≠ 2) (h9 : r ≠ 9) (h12 : r ≠ 12) :
    (transfer size s).x r = s.x r := by
  have h2' : r.val ≠ 2 := by intro h; apply h2; exact Fin.ext h
  have h9' : r.val ≠ 9 := by intro h; apply h9; exact Fin.ext h
  have h12' : r.val ≠ 12 := by intro h; apply h12; exact Fin.ext h
  cases size <;> simp [transfer, transferStore, transferLoad, transferReg,
    exec_memory_eq, execMemory, address, writeback, State.writeX, State.writeV,
    State.readX, Size.bytes, h2', h9', h12']

@[simp] theorem transfer_pc (size : Size) (s : State) :
    (transfer size s).pc = s.pc + 8 := by
  simp [transfer, exec_memory_eq, BitVec.add_assoc]

theorem transfer_mem (size : Size) (s : State) :
    (transfer size s).mem = s.mem.writeLE (s.x 2) size.bytes (s.mem.readLE (s.x 9) size.bytes) := by
  cases size <;> simp [transfer, transferStore, transferLoad, transferReg,
    exec_memory_eq, execMemory, address, writeback, State.writeX, State.writeV,
    State.readX, State.readV, Size.bytes, BitVec.setWidth_setWidth_of_le]

theorem transfer_prefix (c : Context) (history : ByteArray) (off len k : Nat) (size : Size)
    (s : State) (ho : 0 < off) (hh : off ≤ history.size) (hw : size.bytes ≤ off)
    (hk : k + size.bytes ≤ len) (hc : history.size+len ≤ c.args.cap)
    (h2 : s.x 2 = ptr c.args.dst (history.size+k))
    (h9 : s.x 9 = ptr c.args.dst (history.size-off+k))
    (h : Prefix s.mem c.args.dst (history ++ Lz4Spec.matchBytes history off len) (history.size+k)) :
    Prefix (transfer size s).mem c.args.dst
      (history ++ Lz4Spec.matchBytes history off len) (history.size+k+size.bytes) := by
  rw [transfer_mem, h2, h9]
  apply prefix_write
  · have := c.contract.dstNoWrap
    unfold NoWrap at this
    simpa only [ByteArray.size_append, Lz4Spec.matchBytes_size] using (show history.size+len < 2^64 by omega)
  · simp only [ByteArray.size_append, Lz4Spec.matchBytes_size]; omega
  · exact h
  · intro j hj
    rw [Showcase.readLE_byte _ _ _ _ hj]
    change s.mem (ptr (ptr c.args.dst (history.size-off+k)) j) = _
    rw [ptr_ptr]
    simpa only [Nat.add_assoc] using periodic_read s.mem c.args.dst history off len k
      size.bytes ho hh hw hk h j hj

structure CopyRegs (c : Context) (a : Abstract.State) (off len k : Nat) (s : State) : Prop where
  input : s.x 0 = ptr c.args.src a.pos
  inputEnd : s.x 1 = ptr c.args.src c.args.n
  output : s.x 2 = ptr c.args.dst (a.out.size+k)
  outputEnd : s.x 3 = ptr c.args.dst c.args.cap
  outputBase : s.x 4 = c.args.dst
  matchStart : s.x 5 = ptr c.args.dst a.out.size
  offset : s.x 8 = BitVec.ofNat 64 off
  read : s.x 9 = ptr c.args.dst (a.out.size-off+k)
  matchEnd : s.x 10 = ptr c.args.dst (a.out.size+len)
  inputMargin : s.x 16 = ptr c.args.src (c.args.n-17)
  outputMargin : s.x 17 = ptr c.args.dst (c.args.cap-32)

theorem transfer_regs (c : Context) (a : Abstract.State) (off len k : Nat) (size : Size)
    (s : State) (h : CopyRegs c a off len k s) :
    CopyRegs c a off len (k+size.bytes) (transfer size s) := by
  rcases h with ⟨h0,h1,h2,h3,h4,h5,h8,h9,h10,h16,h17⟩
  constructor
  all_goals simp [transfer_other, h0,h1,h2,h3,h4,h5,h8,h9,h10,h16,h17,
    ptr, BitVec.ofNat_add, BitVec.add_assoc, Nat.add_assoc]

theorem transfer_segment (c : Context) (s : State) (size : Size) (j : Nat)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c j)
    (hi : Image.instructions[j]? = some (transferLoad size))
    (hi' : Image.instructions[j+1]? = some (transferStore size))
    (loadOff outOff : Nat)
    (h9 : s.x 9 = ptr c.args.dst loadOff) (h2 : s.x 2 = ptr c.args.dst outOff)
    (hl : loadOff + size.bytes ≤ c.args.cap) (hw : outOff + size.bytes ≤ c.args.cap) :
    Segment c s (transfer size s) 2 := by
  have first : Segment c s (exec (transferLoad size) s) 1 := by
    apply segment_step_at c s hp j _ hi hpc
    apply access_memory_dst c.args s true size (transferReg size) 9 _ loadOff
      (by simp [address, State.readX, h9]) c.contract.dstNoWrap hl
  have placed := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp first.frame
  have hload2 : (exec (transferLoad size) s).x 2 = s.x 2 := by
    cases size <;> simp [transferLoad, transferReg, exec_memory_eq, execMemory,
      address, State.readX, State.writeX, State.writeV, writeback]
  have second : Segment c (exec (transferLoad size) s) (transfer size s) 1 := by
    apply segment_step_at c _ placed (j+1) _ hi'
    · simp [exec_memory_eq, hpc, pc, ptr, BitVec.ofNat_add, Nat.mul_add,
        BitVec.add_assoc]
    · apply access_memory_dst c.args _ false size (transferReg size) 2 _ outOff
        (by change (exec (transferLoad size) s).x 2 = _; rw [hload2, h2]) c.contract.dstNoWrap hw
  exact segment_trans c s _ _ 1 1 first second

#print axioms transfer_prefix
#print axioms transfer_regs
#print axioms transfer_segment
end Lz4W.Paths.T
