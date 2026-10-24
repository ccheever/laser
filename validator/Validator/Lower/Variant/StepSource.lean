import Validator.Showcase.Variant.StepProof

/-!
[inferred] This function initializes scratch before observing it. The source
proof therefore permits the caller's arbitrary scalar/vector scratch state.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — arbitrary scratch entry.
-/
namespace Validator.Lower.Variant
open Showcase
open Showcase.IdentStep (i imm emit observe initial)
open Showcase.IdentStep2
set_option maxRecDepth 4096
set_option maxHeartbeats 2000000
theorem fragment_arbitrary (m : Mem) (a : Spec.Args) (s0 : State)
    (contract : Spec.Contract m a) (hmem : s0.mem = m)
    (h0 : s0.x 0 = a.src) (h1 : s0.x 1 = BitVec.ofNat 64 a.p)
    (h2 : s0.x 2 = a.out) (h3 : s0.x 3 = a.line.setWidth 64)
    (h4 : s0.x 4 = BitVec.ofNat 64 a.lineStart) :
    (exec (a.n+2) program s0).map observe = some (Spec.step m a) := by
  have hn : a.n < 2^64 := by have := contract.size; omega
  have hp : a.p ≤ a.n := by have := contract.cursor; omega
  have hpad : Spec.byteAt m a a.n = 10 := contract.padding a.n (by omega) (by omega)
  let ws := fun j => Spec.space (Spec.byteAt m a j)
  let ids := fun j => Spec.continues (Spec.byteAt m a j) (Spec.byteAt m a (j+1))
  let q := Spec.scan ws (a.n-a.p) a.p
  have qb := scan_bounds ws (a.n-a.p) a.p
  have hq : q ≤ a.n := by dsimp [q]; omega
  have hqsmall : q < 2^64 := by omega
  have hqcol : a.lineStart ≤ q := by have := contract.lineStart; dsimp [q]; omega
  obtain ⟨s1,hc,hx,hm,hr⟩ := constants_correct (a.n+2) s0
  have h10 : s1.x 0 = a.src := by rw [hx]; exact h0
  have h11 : s1.x 1 = BitVec.ofNat 64 a.p := by rw [hx]; exact h1
  have h1m : s1.mem = m := hm.trans hmem
  obtain ⟨s2,hw,h2p,hframe,hr2⟩ := scanning_spec spaceBlock spaceDistance ws
    spaceBlock_correct s1 a.n a.p hr hp hn h11 (by simp [ws, hpad, Spec.space]) (by
      intro t j e hfr hj hje hb he
      exact space_distance t m a j e (hfr.1.trans h1m) (hfr.2.1.trans h10) hj hje hb he)
  change exec (a.n+2) (scanning spaceBody) s1 = some s2 at hw
  have h2m : s2.mem = m := hframe.1.trans h1m
  have h20 : s2.x 0 = a.src := hframe.2.1.trans h10
  obtain ⟨s3,hs,h31,h39,h3m,h30,h32,h33,h34,hr3⟩ := starts_correct (a.n+2) s2 hr2
  have h3p : s3.x 1 = BitVec.ofNat 64 q := h31.trans h2p
  have h3mem : s3.mem = m := h3m.trans h2m
  have h3src : s3.x 0 = a.src := h30.trans h20
  have hflag : s3.x 9 = if Spec.first (Spec.byteAt m a q) then 1 else 0 := by
    rw [h2m,h20,h2p] at h39
    exact h39
  have g2 : s3.x 2 = a.out := by
    rw [h32, hframe.2.2.1, hx]; exact h2
  have g3 : s3.x 3 = a.line.setWidth 64 := by
    rw [h33, hframe.2.2.2.1, hx]; exact h3
  have g4 : s3.x 4 = BitVec.ofNat 64 a.lineStart := by
    rw [h34, hframe.2.2.2.2.1, hx]; exact h4
  cases hfirst : Spec.first (Spec.byteAt m a q) with
  | false =>
    have hz : s3.x 9 = 0 := by simpa [hfirst] using hflag
    have hprog : exec (a.n+2) program s0 = some s3 := by
      simp [program, block, hc, hw, hs, Cond.eval, Arg.eval, imm, hz]
    rw [hprog]
    simp [Spec.step, ws, q, hfirst, observe, h3p, h3mem, hz,
      BitVec.toNat_ofNat, Nat.mod_eq_of_lt hqsmall]
  | true =>
    have ho : s3.x 9 = 1 := by simpa [hfirst] using hflag
    let s4 := s3.setX 7 (s3.x 1)
    have hr4 : Ready s4 := by simpa [Ready, s4, State.setX] using hr3
    have h4p : s4.x 1 = BitVec.ofNat 64 q := by simpa [s4,State.setX] using h3p
    have h4m : s4.mem = m := h3mem
    have h40 : s4.x 0 = a.src := by simpa [s4,State.setX] using h3src
    let e := Spec.scan ids (a.n-q) q
    have eb := scan_bounds ids (a.n-q) q
    have he : e ≤ a.n := by dsimp [e]; omega
    have hesmall : e < 2^64 := by omega
    obtain ⟨s5,hi,h5p,hfr,hr5⟩ := scanning_spec identBlock identDistance ids
      identBlock_correct s4 a.n q hr4 hq hn h4p (by simp [ids,hpad,Spec.continues,Spec.letter]) (by
        intro t j endPos hfr hj hje hb he
        exact ident_distance t m a j endPos (hfr.1.trans h4m) (hfr.2.1.trans h40) hj hje hb he)
    change exec (a.n+2) (scanning identBody) s4 = some s5 at hi
    have h57 : s5.x 7 = BitVec.ofNat 64 q := by
      rw [hfr.2.2.2.2.2.1]
      simpa [s4,State.setX] using h3p
    obtain ⟨s6,hem,h61,h69,h6mem⟩ := Showcase.IdentStep.emit_correct (a.n+2) s5 m a q e
      (hfr.1.trans h4m) h5p h57
      (by rw [hfr.2.2.1]; simpa [s4,State.setX] using g2)
      (by rw [hfr.2.2.2.1]; simpa [s4,State.setX] using g3)
      (by rw [hfr.2.2.2.2.1]; simpa [s4,State.setX] using g4) hqcol
    have hprog : exec (a.n+2) program s0 = some s6 := by
      simp [program, block, hc, hw, hs, Cond.eval, Arg.eval, imm, ho,
        i, Instr.eval, show s3.setX 7 (s3.x 1) = s4 from rfl, hi, hem]
    have h6p : s6.x 1 = BitVec.ofNat 64 e := h61.trans h5p
    have h6flag : s6.x 9 = 1 := by
      rw [h69, hfr.2.2.2.2.2.2]
      simpa [s4,State.setX] using ho
    rw [hprog]
    simp [Spec.step, ws, ids, q, e, hfirst, observe, h6p, h6mem, h6flag,
      BitVec.toNat_ofNat, Nat.mod_eq_of_lt hesmall]


#print axioms fragment_arbitrary
end Validator.Lower.Variant
