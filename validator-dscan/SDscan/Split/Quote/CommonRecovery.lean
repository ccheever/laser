import SDscan.Split.Quote.CommonRegions
import SDscan.Split.Quote.Recovery
import SDscan.Split.Quote.LiveWrites

/-! [inferred] Caller recovery depends only on its initialized frame words,
not on equal instruction bytes elsewhere in memory.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — recover live registers across different immutable images.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem register_zero (s t : Arm64.State) (pc : s.pc = t.pc) (stack : s.sp = t.sp)
    (flags : s.flags = t.flags)
    (gp : ∀ r : Fin 31, r.val ≠ 8 → s.x r = t.x r)
    (vectors : ∀ r : Fin 32, 6 ≤ r.val → s.v r = t.v r) : RegisterAgree 0 s t := by
  refine ⟨pc,stack,flags,?_,?_⟩
  · intro r needed
    rcases needed with different | bit
    · exact gp r different
    · simp at bit
  · intro r needed
    rcases needed with high | bit
    · exact vectors r high
    · simp at bit

theorem recovery_registers (s t : Arm64.State)
    (stack : s.sp = t.sp) (pc : s.pc = t.pc)
    (shared : ∀ r : Fin 31, r.val ∉ [4,8,11,22] → s.x r = t.x r)
    (homes : ∀ off, off+8 ≤ 25904 →
      s.mem.readLE (s.x 6+BitVec.ofNat 64 off) 8 = t.mem.readLE (t.x 6+BitVec.ofNat 64 off) 8)
    (status : s.mem.readLE (s.x 6+0x47e8) 8 = 5#64)
    (vectors : ∀ r : Fin 32, 6 ≤ r.val → s.v r = t.v r) :
    RegisterAgree 0 (execList recovery s) (execList recovery t) := by
  have frame : s.x 6 = t.x 6 := shared 6 (by decide)
  have otherStatus : t.mem.readLE (t.x 6+0x47e8) 8 = 5#64 := by
    have eq := homes 0x47e8 (by decide)
    exact eq.symm.trans status
  have h00 := homes 0x4a00 (by decide)
  have h08 := homes 0x4a08 (by decide)
  have h60 := homes 0x4a60 (by decide)
  have h68 := homes 0x4a68 (by decide)
  have h90 := homes 0x4a90 (by decide)
  have haa0 := homes 0x4aa0 (by decide)
  have haa8 := homes 0x4aa8 (by decide)
  have hab0 := homes 0x4ab0 (by decide)
  have haf8 := homes 0x4af8 (by decide)
  have hb38 := homes 0x4b38 (by decide)
  have hb40 := homes 0x4b40 (by decide)
  have hb48 := homes 0x4b48 (by decide)
  have hb50 := homes 0x4b50 (by decide)
  have hb58 := homes 0x4b58 (by decide)
  have hb60 := homes 0x4b60 (by decide)
  have hb70 := homes 0x4b70 (by decide)
  have hs := homes 0x47e8 (by decide)
  simp only [frame] at h00 h08 h60 h68 h90 haa0 haa8 hab0 haf8 hb38 hb40 hb48 hb50 hb58 hb60 hb70 hs
  apply register_zero
  · simp +instances (maxSteps := 200000) [recovery,execList,exec_sub,stackOperand,condition0,
      Arm64.execMemory,Arm64.execLogical,Arm64.execMoveWide,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
      Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
      Arm64.Width.bits,Arm64.operand,Arm64.shift,quoteFlags,frame,pc,hs,otherStatus,BitVec.ofNat_eq_ofNat]
  · exact stack
  · simp +instances (maxSteps := 200000) [recovery,execList,exec_sub,stackOperand,condition0,
      Arm64.execMemory,Arm64.execLogical,Arm64.execMoveWide,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
      Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
      Arm64.Width.bits,Arm64.operand,Arm64.shift,quoteFlags,frame,hs,otherStatus,BitVec.ofNat_eq_ofNat]
  · intro r eight
    simp +instances (maxSteps := 200000) [recovery,execList,exec_sub,stackOperand,condition0,
      Arm64.execMemory,Arm64.execLogical,Arm64.execMoveWide,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
      Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
      Arm64.Width.bits,Arm64.operand,Arm64.shift,quoteFlags,frame,h00,h08,h60,h68,h90,haa0,haa8,hab0,
      haf8,hb38,hb40,hb48,hb50,hb58,hb60,hb70,hs,otherStatus,BitVec.ofNat_eq_ofNat]
    have cases : r.val = 0 ∨ r.val = 1 ∨ r.val = 2 ∨ r.val = 3 ∨ r.val = 4 ∨ r.val = 5 ∨ r.val = 6 ∨ r.val = 7 ∨ r.val = 8 ∨ r.val = 9 ∨ r.val = 10 ∨ r.val = 11 ∨ r.val = 12 ∨ r.val = 13 ∨ r.val = 14 ∨ r.val = 15 ∨ r.val = 16 ∨ r.val = 17 ∨ r.val = 18 ∨ r.val = 19 ∨ r.val = 20 ∨ r.val = 21 ∨ r.val = 22 ∨ r.val = 23 ∨ r.val = 24 ∨ r.val = 25 ∨ r.val = 26 ∨ r.val = 27 ∨ r.val = 28 ∨ r.val = 29 ∨ r.val = 30 := by omega
    rcases cases with h | h | h | h | h | h | h | h | h | h | h | h | h | h | h | h |
      h | h | h | h | h | h | h | h | h | h | h | h | h | h | h
    all_goals simp [h] at eight ⊢
    all_goals apply shared r
    all_goals simp [h]
  · exact vectors

#print axioms recovery_registers
end SDscan.Split.Quote
