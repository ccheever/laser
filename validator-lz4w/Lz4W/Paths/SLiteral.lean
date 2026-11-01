import Lz4W.Paths.SExec
import Lz4W.Paths.SData
import Lz4W.Paths.SCommon

/-! [observed] The shortcut's literal transfer and offset load are confined to
exact buffers; later offset checks consume the copied logical history.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — loads confined wholly to one buffer.
-/
namespace Lz4W.Paths.S
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000
set_option linter.unusedSimpArgs false

theorem literal_segment (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .shortcut a s) (token len : Nat)
    (hp : a.phase = .literalCopy token len) (hl : len < 15)
    (hi : a.pos+17 ≤ c.args.n) (hc : a.out.size+33 ≤ c.args.cap) :
    Segment c s (literalExec s) 6 := by
  have loc : s.pc = pc c 26 := h.location
  obtain ⟨h0,h1,h2,h3,h4,h5,h16,h17⟩ := h.scalars
  have pr : tokenLength token len ∧ len ≤ Lz4Spec.maxBytes ∧
      s.x 6 = BitVec.ofNat 64 token ∧ s.x 7 = BitVec.ofNat 64 len := by
    simpa only [PhaseRegs, hp] using h.phaseRegs
  have h7 := pr.2.2.2
  apply words_segment c literalWords s h.image
  change WordsSafe c [26,27,28,29,30,31] s
  simp only [WordsSafe, Machine.WordsSafe, and_assoc]
  refine ⟨by decide, loc, ?_, by decide, ?_, ?_, by decide, ?_, ?_,
    by decide, ?_, ?_, by decide, ?_, ?_, by decide, ?_, ?_, trivial⟩
  · apply access_load_source c.args s .q 0 0 (.offset 0) a.pos
    · simpa [address, State.readX] using h0
    · exact c.contract.srcNoWrap
    · change a.pos+16 ≤ c.args.n; omega
  · s_effect
    rw [loc]
    simp [pc, ptr, BitVec.add_assoc]
  · apply access_memory_dst c.args _ false .q 0 2 (.offset 0) a.out.size
    · s_effect
      exact h2
    · exact c.contract.dstNoWrap
    · change a.out.size+16 ≤ c.args.cap; omega
  · s_effect
    rw [loc]
    simp [pc, ptr, BitVec.add_assoc]
  · exact access_none rfl
  · s_effect
    rw [loc]
    simp [pc, ptr, BitVec.add_assoc]
  · exact access_none rfl
  · s_effect
    rw [loc]
    simp [pc, ptr, BitVec.add_assoc]
  · apply access_load_source c.args _ .h 8 0 (.post 2) (a.pos+len)
    · s_effect
      rw [h0,h7]
      exact ptr_ptr c.args.src a.pos len
    · exact c.contract.srcNoWrap
    · change a.pos+len+2 ≤ c.args.n; omega
  · s_effect
    rw [loc]
    simp [pc, ptr, BitVec.add_assoc]
  · exact access_none rfl

theorem literal_facts (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .shortcut a s) (token len : Nat)
    (hp : a.phase = .literalCopy token len) (hl : len < 15)
    (hi : a.pos+17 ≤ c.args.n) (hc : a.out.size+33 ≤ c.args.cap) :
    let b := offsetState c.input (literalState c.input a token len) token
    (literalExec s).pc = pc c 32 ∧
    bytes (literalExec s).mem c.args.dst b.out.size = b.out ∧
    (literalExec s).x 0 = ptr c.args.src b.pos ∧
    (literalExec s).x 2 = ptr c.args.dst b.out.size ∧
    (literalExec s).x 8 = BitVec.ofNat 64 (offsetValue c.input (a.pos+len)) ∧
    (literalExec s).x 12 = BitVec.ofNat 64 b.out.size ∧
    (∀ r : Fin 31, r ≠ 0 → r ≠ 2 → r ≠ 8 → r ≠ 12 → (literalExec s).x r = s.x r) := by
  dsimp only
  let b := offsetState c.input (literalState c.input a token len) token
  have hs : b.out.size = a.out.size+len := by
    dsimp only [b, offsetState]
    apply literal_size
    simp only [input_size]; omega
  obtain ⟨h0,h1,h2,h3,h4,h5,h16,h17⟩ := h.scalars
  have pr : tokenLength token len ∧ len ≤ Lz4Spec.maxBytes ∧
      s.x 6 = BitVec.ofNat 64 token ∧ s.x 7 = BitVec.ofNat 64 len := by
    simpa only [PhaseRegs, hp] using h.phaseRegs
  have h7 := pr.2.2.2
  obtain ⟨v0,v2,v8,v12,other⟩ := literal_exec_regs s
  have seg := literal_segment c a s h token len hp hl hi hc
  have source : bytes (literalMem s) c.args.src c.args.n = c.input := by
    rw [← literal_exec_mem]
    exact (source_of_frame c.contract.srcNoWrap c.contract.dataDisjoint seg.frame).trans h.source
  have addr : s.x 0+s.x 7 = ptr c.args.src (a.pos+len) := by
    rw [h0,h7]
    exact ptr_ptr c.args.src a.pos len
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_, other⟩
  · rw [literal_exec_pc, show s.pc = pc c 26 from h.location]
    simp [pc, ptr, BitVec.add_assoc]
  · rw [literal_exec_mem]
    change bytes (literalMem s) c.args.dst b.out.size = b.out
    dsimp only [literalMem]
    rw [h0,h2]
    exact literal_store s.mem c.args.src c.args.dst c.args.n a.pos len c.input a.out
      h.source h.historyBytes (by omega) (by omega) (by
        have hn := c.contract.dstNoWrap
        unfold NoWrap at hn
        omega)
  · rw [v0, addr]
    change ptr c.args.src (a.pos+len)+2 = ptr c.args.src (a.pos+len+2)
    change ptr (ptr c.args.src (a.pos+len)) 2 = _
    exact ptr_ptr _ _ _
  · rw [v2, h2, h7, hs]
    exact ptr_ptr c.args.dst a.out.size len
  · rw [v8, addr]
    exact snapshot_half (literalMem s) c.args.src c.args.n c.input source (a.pos+len) (by omega)
  · change (literalExec s).x 12 = BitVec.ofNat 64 b.out.size
    rw [v12, h2, h7, h4, hs]
    change ptr (ptr c.args.dst a.out.size) len - c.args.dst = _
    rw [ptr_ptr, ptr_sub_base]

end Lz4W.Paths.S
