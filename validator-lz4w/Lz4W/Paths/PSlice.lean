import Lz4W.Paths.PReady

/-! [observed] Lane P's unconditional frozen match-small slice.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — refine every small-offset word path.
-/
namespace Lz4W.Paths.P
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000

theorem matchSmall_cut (c : Context) (cut : Cut) (a : Abstract.State) (s : State)
    (hr : route c cut a s = .matchSmall) : cut = .matchCopy := by
  cases cut <;> try rfl
  all_goals cases he : a.phase <;> simp_all [route]
  all_goals split at hr <;> simp_all

theorem matchSmallCopy : MatchSmallCopy := by
  intro c cut a s h hr
  have hc := matchSmall_cut c cut a s hr
  subst cut
  obtain ⟨off, len, phase⟩ : ∃ off len, a.phase = .matchCopy off len := by
    have hp := h.phase
    cases he : a.phase <;> simp_all [PhaseAt]
  have regs := h.phaseRegs
  rw [PhaseRegs, phase] at regs
  obtain ⟨offPos, offBound, lenMin, lenMax, reg8, reg9, reg7, endAt152⟩ := regs
  have cur := h.scalars
  change _ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _ at cur
  obtain ⟨src, srcEnd, dst, dstEnd, dstBase, matchStart, srcFast, dstFast⟩ := cur
  have initialBytes := prefix_zero c.args.dst a.out off s.mem h.historyBytes
  by_cases at152 : s.pc = pc c 152
  · have margin : a.out.size + len + 16 ≤ c.args.cap := by
      by_cases over : a.out.size + len + 16 ≤ c.args.cap
      · exact over
      · simp [route, phase, at152, over] at hr
    obtain ⟨otherOff, otherLen, otherPhase, small, _, _⟩ := h.guards at152
    have same := Abstract.Phase.matchCopy.inj (phase.symm.trans otherPhase)
    obtain ⟨rfl, rfl⟩ := same
    obtain ⟨t, k, positive, bound, copy, wherePC, bytes, keep, endPtr⟩ :=
      small_copy_ready c s a.out off len h.image at152 h.limits.2 ⟨offPos, by omega⟩
        offBound lenMin margin initialBytes dst dstEnd reg9 (endAt152 at152) reg8
    exact match_done c a s t off len k h phase (by omega) copy (by omega) wherePC bytes keep endPtr
  · have location := h.location
    change s.pc = pc c 136 ∨ s.pc = pc c 152 at location
    have at136 := location.resolve_right at152
    have routed : a.out.size + len + 32 ≤ c.args.cap ∧ off < 16 := by
      by_cases margin : a.out.size + len + 32 ≤ c.args.cap <;>
        by_cases wide : 16 ≤ off <;>
          simp_all [route, phase]
    let u := execWords headWords s
    obtain ⟨setup, setupPC, setupMem, end10, out2, out9, out8, setupKeep⟩ :=
      head_setup c s a.out.size len off h.image at136 h.limits.2 routed.2 routed.1 dst dstEnd reg7 reg8
    change Segment c s u 9 at setup
    have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint h.image setup.frame
    have uBytes : Prefix c.args.dst a.out off 0 u.mem := by
      rw [show u.mem = s.mem from setupMem]
      exact initialBytes
    have u3 : u.x 3 = ptr c.args.dst c.args.cap := (setupKeep 3 (by decide)).trans dstEnd
    obtain ⟨t, k, positive, bound, copy, wherePC, bytes, keep, endPtr⟩ :=
      small_copy_ready c u a.out off len image setupPC h.limits.2 ⟨offPos, routed.2⟩
        offBound lenMin (by omega) uBytes (out2.trans dst) u3 (out9.trans reg9) end10 (out8.trans reg8)
    have segment := segment_trans c s u t 9 k setup copy
    exact match_done c a s t off len (9+k) h phase (by omega) segment (by omega)
      wherePC bytes (stable_trans setupKeep keep) endPtr


end Lz4W.Paths.P
