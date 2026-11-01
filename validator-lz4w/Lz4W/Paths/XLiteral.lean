import Lz4W.Paths.XResults

/-! [observed] The frozen literal-extension slice, without additional hypotheses.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — word 52 through the terminated extension.
-/
namespace Lz4W.Paths.X
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

theorem literalExtension : LiteralExtension := by
  intro c cut a s h hr
  have hc := (route_literalExtension c cut a s).mp hr
  subst cut
  have phase : ∃ token, a.phase = .literalLength token := by
    have hp := h.phase
    cases he : a.phase <;> simp_all [PhaseAt]
  obtain ⟨token, hphase⟩ := phase
  have regs : token < 256 ∧ token/16 = 15 ∧ s.x 6 = BitVec.ofNat 64 token ∧ s.x 7 = 15 := by
    simpa [PhaseRegs, hphase] using h.phaseRegs
  obtain ⟨htoken, hsat, htokenReg, htotalReg⟩ := regs
  have cursors : s.x 0 = ptr c.args.src a.pos ∧ s.x 1 = ptr c.args.src c.args.n ∧
      s.x 2 = ptr c.args.dst a.out.size ∧ s.x 3 = ptr c.args.dst c.args.cap ∧
      s.x 4 = c.args.dst ∧ s.x 5 = ptr c.args.dst (a.lastMatch.getD 0) ∧
      s.x 16 = ptr c.args.src (c.args.n-17) ∧ s.x 17 = ptr c.args.dst (c.args.cap-32) := by
    simpa [Cursors, hphase] using h.scalars
  obtain ⟨h0, h1, h2, h3, h4, h5, h16, h17⟩ := cursors
  have cap64 : c.args.cap < 2^64 := by
    have hn := c.contract.dstNoWrap
    unfold NoWrap at hn
    omega
  let rem := c.args.cap-a.out.size
  obtain ⟨u, hsetup, hsetupStable, hloop⟩ := setup_run c false a.pos a.out.size s
    h.location h.image h0 h1 h2 h3 h.capacity cap64 (fun _ => htotalReg)
  have hsetup' : Segment c s u 1 := by simpa [setupTrace] using hsetup
  obtain ⟨t, k, hk, hbound, hrun, hloopStable, houtcome⟩ :=
    extension_run c false a.pos 15 rem u h.position (by decide) (by dsimp [rem]; omega) hloop
      (by rw [hsetupStable.1]; exact h.source)
  have hsegment : Segment c s t (1+k) := segment_trans c s u t 1 k hsetup' hrun
  have hstable : ExtStable s t := extStable_trans hsetupStable hloopStable
  unfold ExtensionOutcome at houtcome
  cases hext : Lz4Spec.extension c.input rem a.pos 15 with
  | none =>
    rw [hext] at houtcome
    obtain ⟨b, hb⟩ := literal_refused c.input c.args.cap a token hphase hsat
      (by simpa using h.position) hext
    apply finish_refused c .literalLength .literalExtensionCapacity a b s t (1+k)
      h hsegment hstable hb houtcome
    unfold credit cutWeight
    omega
  | some pair =>
    obtain ⟨len, next⟩ := pair
    rw [hext] at houtcome
    obtain ⟨hpc, hcursor, hlength, hsteps⟩ := houtcome
    have bounds := Lz4Spec.extension_bounds c.input rem a.pos 15 len next hext
    obtain ⟨hlower, hupper, hprogress, hnext⟩ := bounds
    have hread := literal_length_success c.input c.args.cap rem a.pos len next token hsat hext
      (by dsimp [rem]; omega)
    let b : Abstract.State := {a with pos := next, phase := .literalCopy token len}
    have hab : Abstract.step c.input c.args.cap a = b := by simp [Abstract.step, hphase, hread, b]
    obtain ⟨habs, hans⟩ := advance_step c.input c.args.cap a b hab (by simp [hphase, Machine.phaseRank])
    have hinv : LoopInv c .literalCopy b t := {
      limits := h.limits
      position := by simpa [b] using hnext
      capacity := h.capacity
      lastBound := h.lastBound
      location := hpc
      phase := trivial
      guards := trivial
      scalars := by
        simp only [Cursors, b]
        exact ⟨hcursor, (stable_reg hstable 1 (by decide)).trans h1,
          (stable_reg hstable 2 (by decide)).trans h2,
          (stable_reg hstable 3 (by decide)).trans h3,
          (stable_reg hstable 4 (by decide)).trans h4,
          (stable_reg hstable 5 (by decide)).trans h5,
          (stable_reg hstable 16 (by decide)).trans h16,
          (stable_reg hstable 17 (by decide)).trans h17⟩
      phaseRegs := by
        simp only [PhaseRegs, b, tokenLength]
        refine ⟨⟨htoken, ?_⟩, ?_, (stable_reg hstable 6 (by decide)).trans htokenReg, hlength⟩
        · omega
        · have hc := h.limits.2
          dsimp [rem] at hupper
          omega
      source := by rw [hstable.1]; exact h.source
      historyBytes := by change bytes t.mem c.args.dst a.out.size = a.out; rw [hstable.1]; exact h.historyBytes
      image := by rw [hstable.1]; exact h.image
      frame := frame_trans h.frame hsegment.frame
      abi := abi_trans h.abi hsegment.abi
      answer := hans.trans h.answer }
    refine Or.inl ⟨.literalCopy, b, t, 1+k, by omega, hsegment, hinv, habs, ?_, ?_⟩
    · unfold credit cutWeight
      simp only [b]
      have hp := h.position
      have hn : next ≤ c.args.n := by simpa using hnext
      omega
    · unfold credit cutWeight
      simp only [b]
      have hp := h.position
      have hn : next ≤ c.args.n := by simpa using hnext
      omega

#print axioms literalExtension
end Lz4W.Paths.X
