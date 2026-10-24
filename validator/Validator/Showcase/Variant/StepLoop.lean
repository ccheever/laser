import Validator.Showcase.Variant.StepPair

/-!
[inferred] Step-specific loop invariant and sufficient fuel, shared by the
whitespace and identifier phases of this step. Generic while_rule lives in
FragmentLemmas; this module knows the program's cursor/distance registers.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — advance through padding to a boundary.
-/
namespace Validator.Showcase
namespace IdentStep2
open IdentStep

theorem scanning_correct (body : Stmt) (distance : State → U64)
    (s0 : State) (e f : Nat)
    (body_ok : ∀ f s, Ready s → Frame s0 s → (s0.x 1).toNat ≤ (s.x 1).toNat →
      (s.x 1).toNat ≤ e → ∃ t, exec f body s = some t ∧
      t.x 1 = s.x 1 + distance s ∧ t.x 5 = distance s ∧ Frame s t ∧ Ready t)
    (hr : Ready s0) (hp : (s0.x 1).toNat ≤ e)
    (he : e < 2^64) (hf : e - (s0.x 1).toNat + 1 < f)
    (classified : ∀ s, Frame s0 s → (s0.x 1).toNat ≤ (s.x 1).toNat → (s.x 1).toNat ≤ e →
      (distance s).toNat = min 32 (e - (s.x 1).toNat)) :
    ∃ t, exec f (scanning body) s0 = some t ∧ t.x 1 = BitVec.ofNat 64 e ∧
      Frame s0 t ∧ Ready t := by
  let inv := fun s : State => Frame s0 s ∧ Ready s ∧ (s0.x 1).toNat ≤ (s.x 1).toNat ∧ (s.x 1).toNat ≤ e ∧
    (s.x 5 ≠ 32 → (s.x 1).toNat = e)
  let rank := fun s : State => if s.x 5 = 32 then e-(s.x 1).toNat+1 else 0
  have step : ∀ k s, inv s → (eq 5 32).eval s = true → ∃ t,
      exec k body s = some t ∧ inv t ∧ rank t < rank s := by
    intro k s hs hc
    rcases hs with ⟨hframe,hready,hlower,hpos,hstop⟩
    have hc' : s.x 5 = 32 := by simpa [eq, Cond.eval, imm, Arg.eval] using hc
    obtain ⟨t,ht,hcur,hd,hfr,hready'⟩ := body_ok k s hready hframe hlower hpos
    have hdist := classified s hframe hlower hpos
    have hsum : (s.x 1).toNat + (distance s).toNat ≤ e := by omega
    have hcur' : (t.x 1).toNat = (s.x 1).toNat + (distance s).toNat := by
      rw [hcur, BitVec.toNat_add, Nat.mod_eq_of_lt (by omega)]
    have hlast : t.x 5 ≠ 32 → (t.x 1).toNat = e := by
      intro hne
      have hne' : (distance s).toNat ≠ 32 := by
        intro h
        apply hne
        rw [hd]
        apply BitVec.eq_of_toNat_eq
        simpa using h
      omega
    refine ⟨t,ht, ⟨frame_trans hframe hfr,hready',by omega,by omega,hlast⟩, ?_⟩
    dsimp [rank]
    rw [hc']
    change (if t.x 5 = 32#64 then e-(t.x 1).toNat+1 else 0) < e-(s.x 1).toNat+1
    split
    · rename_i ht32
      have h32 : (distance s).toNat = 32 := by rw [← hd, ht32]; rfl
      omega
    · omega
  let s1 := s0.setX 5 32
  have hinit : inv s1 := by
    simpa [inv, s1, Frame, Ready, State.setX, hp] using hr
  have hrank : rank s1 < f := by simpa [rank, s1, State.setX] using hf
  obtain ⟨t,ht,hinv,hstop⟩ := while_rule (eq 5 32) body inv rank step f s1 hinit hrank
  rcases hinv with ⟨hframe,hready,hlower,hpos,hlast⟩
  have heq : (t.x 1).toNat = e := hlast (by simpa [eq, Cond.eval, imm, Arg.eval] using hstop)
  refine ⟨t, ?_, ?_, hframe, hready⟩
  · simpa [scanning, i, Instr.eval, Arg.eval, imm, s1] using ht
  · apply BitVec.eq_of_toNat_eq
    simpa [BitVec.toNat_ofNat, Nat.mod_eq_of_lt he] using heq

end IdentStep2
namespace IdentStep2
open IdentStep

theorem scanning_spec (body : Stmt) (distance : State → U64) (keep : Nat → Bool)
    (body_ok : ∀ f s, Ready s → ∃ t, exec f body s = some t ∧
      t.x 1 = s.x 1 + distance s ∧ t.x 5 = distance s ∧ Frame s t ∧ Ready t)
    (s : State) (n p : Nat) (hr : Ready s) (hp : p ≤ n) (hn : n < 2^64)
    (h1 : s.x 1 = BitVec.ofNat 64 p) (sentinel : keep n = false)
    (classify : ∀ t j e, Frame s t → t.x 1 = BitVec.ofNat 64 j → j ≤ e →
      (∀ u, j ≤ u → u < e → keep u = true) → keep e = false →
      (distance t).toNat = min 16 (e-j)) :
    ∃ t, exec (n+2) (scanning (paired body)) s = some t ∧
      t.x 1 = BitVec.ofNat 64 (Spec.scan keep (n-p) p) ∧ Frame s t ∧ Ready t := by
  let e := Spec.scan keep (n-p) p
  have hb := scan_bounds keep (n-p) p
  have he : e ≤ n := by dsimp [e]; omega
  have hnat : (s.x 1).toNat = p := by
    rw [h1, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega)]
  let dist := fun t : State => BitVec.ofNat 64 (min 32 (e-(t.x 1).toNat))
  refine scanning_correct (paired body) dist s e (n+2) ?_ hr
    (by dsimp [e]; omega) (by omega) (by omega) ?_
  · intro f t hrt hfr hl hu
    apply paired_correct body distance body_ok f t e hrt hu (by omega)
    intro u j hfr2 hlow hj hje
    apply classify u j e (frame_trans hfr hfr2) hj hje
    · intro v hv hve
      apply scan_before keep (n-p) p v (by omega) hve
    · apply scan_boundary keep (n-p) p
      simpa [Nat.add_sub_of_le hp] using sentinel
  · intro t _ _ _
    simp [dist, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (show min 32 (e-(t.x 1).toNat) < 2^64 by omega)]

end IdentStep2
end Validator.Showcase
