import Lz4W.Paths.LTailStage

/-! [inferred] Exact literal-copy loops consume whole Q transfers followed by
the four selected scalar tails.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — exact 16/8/4/2/1 copies.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 800000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem literal_exact_tail (c : Context) (a : Abstract.State) (original s : State)
    (copied rem : Nat) (h : LiteralState c a original s copied)
    (hpc : s.pc = pc c 93) (hx7 : s.x 7 = BitVec.ofNat 64 rem) (hr : rem < 16)
    (hin : a.pos+copied+rem ≤ c.args.n) (hout : a.out.size+copied+rem ≤ c.args.cap) :
    ∃ t k, 0 < k ∧ k ≤ 12 ∧ Segment c s t k ∧
      LiteralState c a original t (copied+rem) ∧
      t.pc = pc c 105 ∧ t.x 7 = BitVec.ofNat 64 rem := by
  have hparts := tailParts rem hr
  obtain ⟨s8,k8,h8p,h8b,h8,h8s,h8pc,h8r⟩ := tail_stage c a original s copied rem 93 3 .x
    h hpc hx7 (by decide) (by simpa using word_93)
    (by simpa [literalLoad, Size.bytes] using word_94) (by simpa [literalStore, Size.bytes] using word_95)
    rfl (by omega) (by omega)
  obtain ⟨s4,k4,h4p,h4b,h4,h4s,h4pc,h4r⟩ := tail_stage c a original s8
    (copied+tailPart rem 3) rem 96 2 .w h8s h8pc h8r (by decide)
    (by simpa using word_96) (by simpa [literalLoad, Size.bytes] using word_97)
    (by simpa [literalStore, Size.bytes] using word_98) rfl (by omega) (by omega)
  obtain ⟨s2,k2,h2p,h2b,h2,h2s,h2pc,h2r⟩ := tail_stage c a original s4
    (copied+tailPart rem 3+tailPart rem 2) rem 99 1 .h h4s h4pc h4r (by decide)
    (by simpa using word_99) (by simpa [literalLoad, Size.bytes] using word_100)
    (by simpa [literalStore, Size.bytes] using word_101) rfl (by omega) (by omega)
  obtain ⟨s1,k1,h1p,h1b,h1,h1s,h1pc,h1r⟩ := tail_stage c a original s2
    (copied+tailPart rem 3+tailPart rem 2+tailPart rem 1) rem 102 0 .b h2s h2pc h2r (by decide)
    (by simpa using word_102) (by simpa [literalLoad, Size.bytes] using word_103)
    (by simpa [literalStore, Size.bytes] using word_104) rfl (by omega) (by omega)
  refine ⟨s1,k8+k4+k2+k1, by omega, by omega,
    segment_trans c s s2 s1 (k8+k4+k2) k1
      (segment_trans c s s4 s2 (k8+k4) k2
        (segment_trans c s s8 s4 k8 k4 h8 h4) h2) h1, ?_, h1pc, h1r⟩
  have he : copied+tailPart rem 3+tailPart rem 2+tailPart rem 1+tailPart rem 0 = copied+rem := by omega
  simpa only [he] using h1s

def exact16Update (s : State) : State := execute [90,91,92] s

theorem exact16_update (s : State) (rem : Nat) (hr : 16 ≤ rem) (hb : rem < 2^64)
    (hx7 : s.x 7 = BitVec.ofNat 64 rem) :
    exact16Update s =
      {s.writeX 7 (BitVec.ofNat 64 (rem-16)) true with
        flags := cmpFlags (BitVec.ofNat 64 (rem-16)) 16,
        pc := if 16 ≤ rem-16 then s.pc + BitVec.ofInt 64 (-8) else s.pc+12} := by
  have hd : rem-16 < 2^64 := by omega
  have h77 : (7 : Fin 31).val = 7 := rfl
  have hflag : condition (addWithCarry (BitVec.ofNat 64 (rem-16))
      18446744073709551599#64 true).2 2#4 = decide (16 ≤ rem-16) := by
    simpa [Nat.mod_eq_of_lt hd] using condition_hs (BitVec.ofNat 64 (rem-16)) 16
  simp only [exact16Update, execute, Machine.execWords, word_90, word_91, word_92, exec_sub, exec_cmp, Lower.exec_branchCond]
  simp [operandSP,
    cmpFlags, operand, State.read, State.readX, State.writeX, shift, Width.bits,
    hx7, h77, hflag, BitVec.ofNat_sub_ofNat_of_le (w := 64) rem 16 (by decide) hr,
    Nat.mod_eq_of_lt hd, BitVec.add_assoc]

theorem exact16_update_segment (c : Context) (s : State)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 90) :
    Segment c s (exact16Update s) 3 := by
  apply follows_segment c [90,91,92] s hp
  simp [Follows, Machine.WordsSafe, and_assoc, exec_sub, exec_cmp, Lower.exec_branchCond, operandSP,
    operand, State.read, State.readX, State.writeX, shift, Width.bits,
    hpc, AccessSafe, accesses, pc, ptr, BitVec.add_assoc]

theorem literal_exact16_round (c : Context) (a : Abstract.State) (original s : State)
    (copied rem : Nat) (h : LiteralState c a original s copied)
    (hpc : s.pc = pc c 88) (hx7 : s.x 7 = BitVec.ofNat 64 rem)
    (hr : 16 ≤ rem) (hb : rem < 2^64)
    (hin : a.pos+copied+rem ≤ c.args.n) (hout : a.out.size+copied+rem ≤ c.args.cap) :
    ∃ t, Segment c s t 5 ∧ LiteralState c a original t (copied+16) ∧
      t.pc = (if 16 ≤ rem-16 then pc c 88 else pc c 93) ∧
      t.x 7 = BitVec.ofNat 64 (rem-16) := by
  let u := literalTransfer .q s
  have hs := literalTransfer_segment c .q s 88 h.image hpc
    (by simpa [literalLoad, Size.bytes] using word_at 88 (by decide))
    (by simpa [literalStore, Size.bytes] using word_at 89 (by decide))
    (a.pos+copied) (a.out.size+copied) h.x0 h.x2 (by change a.pos+copied+16 ≤ c.args.n; omega)
      (by change a.out.size+copied+16 ≤ c.args.cap; omega)
  have hu := h.transfer .q (by change a.pos+copied+16 ≤ c.args.n; omega)
    (by change a.out.size+copied+16 ≤ c.args.cap; omega)
  have upc : u.pc = pc c 90 := by simp [u, hpc, pc, ptr, BitVec.add_assoc]
  have ux7 : u.x 7 = BitVec.ofNat 64 rem :=
    (literalTransfer_other .q s 7 (by decide) (by decide) (by decide)).trans hx7
  have ht := exact16_update_segment c u hu.image upc
  have he := exact16_update u rem hr hb ux7
  refine ⟨exact16Update u, segment_trans c s u _ 2 3 hs ht, ?_, ?_, ?_⟩
  · apply hu.forward ht
    · rw [he]; rfl
    · rw [he]; rfl
    · rw [he]; rfl
    · intro r hr'
      rw [he]
      have hn : r.val ≠ 7 := by simp only [List.mem_cons, List.not_mem_nil, or_false] at hr'; omega
      simp [State.writeX, hn, u]
  · rw [he, upc]
    split <;> simp_all [pc, ptr, BitVec.add_assoc]
  · rw [he]; rfl

end Lz4W.Paths.L
