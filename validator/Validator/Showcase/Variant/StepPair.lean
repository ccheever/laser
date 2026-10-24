import Validator.Showcase.Variant.StepDistance

/-!
[inferred] Composition of the two blocks, including the first-block early exit.
Frame and Ready expose precisely the state that classification may depend on.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — 32-byte variant progress.
-/
namespace Validator.Showcase.IdentStep2
open IdentStep

theorem paired_correct (body : Stmt) (distance : State → U64)
    (body_ok : ∀ f s, Ready s → ∃ t, exec f body s = some t ∧
      t.x 1 = s.x 1 + distance s ∧ t.x 5 = distance s ∧ Frame s t ∧ Ready t)
    (f : Nat) (s : State) (e : Nat) (hr : Ready s)
    (hp : (s.x 1).toNat ≤ e) (he : e < 2^64)
    (classify : ∀ t j, Frame s t → (s.x 1).toNat ≤ j → t.x 1 = BitVec.ofNat 64 j → j ≤ e →
      (distance t).toNat = min 16 (e-j)) :
    ∃ t, exec f (paired body) s = some t ∧
      t.x 1 = s.x 1 + BitVec.ofNat 64 (min 32 (e-(s.x 1).toNat)) ∧
      t.x 5 = BitVec.ofNat 64 (min 32 (e-(s.x 1).toNat)) ∧ Frame s t ∧ Ready t := by
  obtain ⟨t,ht,hcur,hd,hfr,hrt⟩ := body_ok f s hr
  have hdist := classify s (s.x 1).toNat (frame_refl s) (by omega) (by simp) hp
  have htpos : (t.x 1).toNat = (s.x 1).toNat + min 16 (e-(s.x 1).toNat) := by
    rw [hcur, BitVec.toNat_add, hdist, Nat.mod_eq_of_lt (by omega)]
  by_cases hfull : distance s = 16#64
  · have hd16 : min 16 (e-(s.x 1).toNat) = 16 := by rw [← hdist,hfull]; rfl
    obtain ⟨u,hu,hcur2,hd2,hfr2,hru⟩ := body_ok f t hrt
    have hdist2 := classify t (t.x 1).toNat hfr (by omega) (by simp) (by omega)
    have hsum : distance s + distance t = BitVec.ofNat 64 (min 32 (e-(s.x 1).toNat)) := by
      apply BitVec.eq_of_toNat_eq
      simp only [BitVec.toNat_add, hdist, hdist2, BitVec.toNat_ofNat]
      omega
    let v := u.setX 5 (u.x 5 + 16)
    refine ⟨v, ?_, ?_, ?_, ?_, ?_⟩
    · simp [paired, ht, eq, Cond.eval, Arg.eval, imm, hd, hfull, hu,
        i, Instr.eval, IntOp.eval, v]
    · change u.x 1 = _
      rw [hcur2, hcur, BitVec.add_assoc, hsum]
    · change u.x 5 + 16 = _
      rw [hd2]
      change distance t + 16#64 = _
      rw [← hfull, BitVec.add_comm, hsum]
    · simpa [v, Frame, State.setX] using frame_trans hfr hfr2
    · simpa [v, Ready, State.setX] using hru
  · have hshort : min 16 (e-(s.x 1).toNat) < 16 := by
      by_cases h : min 16 (e-(s.x 1).toNat) < 16
      · exact h
      apply False.elim
      apply hfull
      apply BitVec.eq_of_toNat_eq
      change (distance s).toNat = 16
      rw [hdist]
      omega
    have hdeq : distance s = BitVec.ofNat 64 (min 32 (e-(s.x 1).toNat)) := by
      apply BitVec.eq_of_toNat_eq
      simp only [hdist, BitVec.toNat_ofNat]
      omega
    refine ⟨t, ?_, by simpa [hdeq] using hcur, hd.trans hdeq, hfr, hrt⟩
    simp [paired, ht, eq, Cond.eval, Arg.eval, imm, hd, hfull]

end Validator.Showcase.IdentStep2
