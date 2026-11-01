import Lz4W.Paths.TTests

/-! [inferred] Capacity refusal and the two physical entries to the exact tail.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — capacity is checked before computing the match end.
-/
namespace Lz4W.Paths.T
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

theorem start136 (c : Context) (a : Abstract.State) (off len : Nat) (s : State)
    (h : LoopInv c .matchCopy a s) (ha : a.phase = .matchCopy off len)
    (hpc : s.pc = pc c 136) (hlen : a.out.size+len ≤ c.args.cap)
    (htail : c.args.cap < a.out.size+len+32) :
    ∃ t, Segment c s t 7 ∧ CopyRegs c a off len 0 t ∧ t.mem = s.mem ∧ t.pc = pc c 205 := by
  have regs := h.phaseRegs
  rw [PhaseRegs,ha] at regs
  obtain ⟨ho,hh,hl,hlmax,h8,h9,h7,h10⟩ := regs
  have curs := h.scalars
  change s.x 0 = _ ∧ s.x 1 = _ ∧ s.x 2 = _ ∧ s.x 3 = _ ∧ s.x 4 = _ ∧ s.x 5 = _ ∧ s.x 16 = _ ∧ s.x 17 = _ at curs
  simp only [ha] at curs
  obtain ⟨h0,h1,h2,h3,h4,h5,h16,h17⟩ := curs
  have rem : s.x 3-s.x 2 = BitVec.ofNat 64 (c.args.cap-a.out.size) := by rw [h3,h2,ptr_sub_ptr _ _ _ h.capacity]
  have remain : BitVec.ofNat 64 (c.args.cap-a.out.size) - s.x 7 =
      BitVec.ofNat 64 (c.args.cap-a.out.size-len) := by
    rw [h7]
    simpa only [ptr,BitVec.zero_add] using
      ptr_sub_ptr (0#64) (c.args.cap-a.out.size) len (by omega)
  have guardCap : (BitVec.ofNat 64 (c.args.cap-a.out.size) < s.x 7) = False := by
    rw [h7,BitVec.lt_def,nat64 _ (by have := c.contract.dstNoWrap; unfold NoWrap at this; omega),
      nat64 _ (by unfold Lz4Spec.maxBytes at hlmax; omega)]
    apply propext
    constructor
    · intro bad; omega
    · intro bad; cases bad
  have guardTail : BitVec.ofNat 64 (c.args.cap-a.out.size-len) < (32#64) := by
    rw [BitVec.lt_def,nat64 _ (by have := c.contract.dstNoWrap; unfold NoWrap at this; omega)]
    change c.args.cap-a.out.size-len < 32; omega
  let t := execs [136,137,138,139,140,141,142] s
  have chain : Chain c [136,137,138,139,140,141,142] s := by
    simp [-Lower.exec_add,Chain, Machine.WordsSafe, and_assoc,ops,State.readX,State.writeX,hpc,rem,remain,guardCap,
      AccessSafe,accesses,pc,ptr,BitVec.add_assoc]
  have mem : t.mem = s.mem := by simp [-Lower.exec_add,t,execs, Machine.execWords,ops,State.writeX]
  have loc : t.pc = pc c 205 := by
    simp [-Lower.exec_add,t,execs, Machine.execWords,ops,State.readX,State.writeX,hpc,rem,remain,guardCap,
      guardTail,pc,ptr,BitVec.add_assoc]
  refine ⟨t,chain_segment c _ s h.image chain,?_,mem,loc⟩
  constructor
  all_goals simp [-Lower.exec_add,t,execs, Machine.execWords,ops,State.readX,State.writeX,
    h0,h1,h2,h3,h4,h5,h8,h9,h7,h16,h17,Fin.val_ofNat,ptr,BitVec.ofNat_add,BitVec.add_assoc]
  all_goals try rfl

theorem start152 (c : Context) (a : Abstract.State) (off len : Nat) (s : State)
    (h : LoopInv c .matchCopy a s) (ha : a.phase = .matchCopy off len)
    (hpc : s.pc = pc c 152) (hlen : a.out.size+len ≤ c.args.cap)
    (htail : c.args.cap < a.out.size+len+16) :
    ∃ t, Segment c s t 3 ∧ CopyRegs c a off len 0 t ∧ t.mem = s.mem ∧ t.pc = pc c 205 := by
  have regs := h.phaseRegs
  rw [PhaseRegs,ha] at regs
  obtain ⟨ho,hh,hl,hlmax,h8,h9,h7,h10⟩ := regs
  have h10 := h10 hpc
  have curs := h.scalars
  change s.x 0 = _ ∧ s.x 1 = _ ∧ s.x 2 = _ ∧ s.x 3 = _ ∧ s.x 4 = _ ∧ s.x 5 = _ ∧ s.x 16 = _ ∧ s.x 17 = _ at curs
  simp only [ha] at curs
  obtain ⟨h0,h1,h2,h3,h4,h5,h16,h17⟩ := curs
  have rem : s.x 3-s.x 10 = BitVec.ofNat 64 (c.args.cap-(a.out.size+len)) := by rw [h3,h10,ptr_sub_ptr _ _ _ hlen]
  have guardTail : BitVec.ofNat 64 (c.args.cap-(a.out.size+len)) < (16#64) := by
    rw [BitVec.lt_def,nat64 _ (by have := c.contract.dstNoWrap; unfold NoWrap at this; omega)]
    change c.args.cap-(a.out.size+len) < 16; omega
  let t := execs [152,153,154] s
  have chain : Chain c [152,153,154] s := by
    simp [-Lower.exec_add,Chain, Machine.WordsSafe, and_assoc,ops,State.readX,State.writeX,hpc,AccessSafe,accesses,
      pc,ptr,BitVec.add_assoc]
  have mem : t.mem = s.mem := by simp [-Lower.exec_add,t,execs, Machine.execWords,ops,State.writeX]
  have loc : t.pc = pc c 205 := by
    simp [-Lower.exec_add,t,execs, Machine.execWords,ops,State.readX,State.writeX,hpc,rem,
      guardTail,pc,ptr,BitVec.add_assoc]
  refine ⟨t,chain_segment c _ s h.image chain,?_,mem,loc⟩
  constructor
  all_goals simp [-Lower.exec_add,t,execs, Machine.execWords,ops,State.readX,State.writeX,
    h0,h1,h2,h3,h4,h5,h8,h9,h7,h10,h16,h17,Fin.val_ofNat,ptr,BitVec.ofNat_add,BitVec.add_assoc]
  all_goals intro bad; cases bad

-- [inferred] This branch stops at the common refused cut; M supplies its RET.
theorem capacity_refusal (c : Context) (a : Abstract.State) (off len : Nat) (s : State)
    (h : LoopInv c .matchCopy a s) (ha : a.phase = .matchCopy off len)
    (hpc : s.pc = pc c 136) (hover : c.args.cap < a.out.size+len) :
    ∃ t, Segment c s t 3 ∧ t.mem = s.mem ∧ t.pc = pc c 234 := by
  have regs := h.phaseRegs
  rw [PhaseRegs,ha] at regs
  obtain ⟨ho,hh,hl,hlmax,h8,h9,h7,h10⟩ := regs
  have h2 := h.scalars.2.2.1
  have h3 := h.scalars.2.2.2.1
  have rem : s.x 3-s.x 2 = BitVec.ofNat 64 (c.args.cap-a.out.size) := by rw [h3,h2,ptr_sub_ptr _ _ _ h.capacity]
  have guardCap : BitVec.ofNat 64 (c.args.cap-a.out.size) < s.x 7 := by
    rw [h7,BitVec.lt_def,nat64 _ (by have := c.contract.dstNoWrap; unfold NoWrap at this; omega),
      nat64 _ (by unfold Lz4Spec.maxBytes at hlmax; omega)]
    omega
  let t := execs [136,137,138] s
  have chain : Chain c [136,137,138] s := by
    simp [-Lower.exec_add,Chain, Machine.WordsSafe, and_assoc,ops,State.readX,State.writeX,hpc,
      AccessSafe,accesses,pc,ptr,BitVec.add_assoc]
  refine ⟨t,chain_segment c _ s h.image chain,?_,?_⟩
  · simp [-Lower.exec_add,t,execs, Machine.execWords,ops,State.writeX]
  · simp [-Lower.exec_add,t,execs, Machine.execWords,ops,State.readX,State.writeX,hpc,rem,guardCap,
      pc,ptr,BitVec.add_assoc]

#print axioms start136
#print axioms start152
#print axioms capacity_refusal
end Lz4W.Paths.T
