import Lz4W.Paths.LReady
import Lz4W.Paths.LExactLoop
import Lz4W.Paths.LDepart
import Lz4W.Paths.LRefuse
import Lz4W.Paths.LRestore

/-! [observed] Slice L's exact literal-copy path, at its frozen type.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — exact tails and departure.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem literalTailCopy : LiteralTailCopy := by
  intro c cut a s h hr
  have hc := literal_route_cut c cut a s (Or.inr hr)
  subst cut
  obtain ⟨token,len,hp⟩ : ∃ token len, a.phase = .literalCopy token len := by
    have hf := h.phase
    cases he : a.phase <;> simp_all [PhaseAt]
  by_cases hin : a.pos+len ≤ c.args.n
  · by_cases hout : a.out.size+len ≤ c.args.cap
    · have hmargin : ¬(a.pos+len+32 ≤ c.args.n ∧ a.out.size+len+32 ≤ c.args.cap) := by
        intro hg
        simp [route,hp,hg] at hr
      obtain ⟨u,su,hu,upc,u7,u10,u11,ulive⟩ := literal_ready c a s token len h hp hin hout
      have upc' : u.pc = pc c 86 := by simpa only [hmargin,↓reduceIte] using upc
      have hregs : tokenLength token len ∧ len ≤ Lz4Spec.maxBytes ∧
          s.x 6 = BitVec.ofNat 64 token ∧ s.x 7 = BitVec.ofNat 64 len := by
        simpa only [PhaseRegs,hp] using h.phaseRegs
      have hb : len < 2^64 := by have := hregs.2.1; unfold Lz4Spec.maxBytes at this; omega
      obtain ⟨v,k,hkp,hkb,sv,hv,vpc⟩ := literal_exact_copy c a u u 0 len hu upc' u7 hb
        (by simpa using hin) (by simpa using hout)
      simp only [Nat.zero_add] at hv
      have v1 : v.x 1 = ptr c.args.src c.args.n :=
        (hv.stable 1 (by decide)).trans ((ulive 1 (by decide)).trans h.scalars.2.1)
      have v6 : v.x 6 = BitVec.ofNat 64 token :=
        (hv.stable 6 (by decide)).trans ((ulive 6 (by decide)).trans hregs.2.2.1)
      obtain ⟨t,st,ht,tpc,t7⟩ := literal_exact_depart c a u v len token hv vpc v1 v6 hregs.1 hin
      have whole := segment_trans c s v t (13+k) 3 (segment_trans c s u v 13 k su sv) st
      apply literal_success_result c a s t token len len (13+k+3) h hp hin hout whole
        (by omega) (by omega) ht.memory (Nat.le_refl _) ht.x0 ht.x2
      · intro r hr'
        apply (ht.stable r ?_).trans (ulive r hr')
        simp only [List.mem_cons,List.not_mem_nil,or_false] at hr' ⊢
        omega
      · exact tpc
      · intro _; exact t7
    · exact literal_guard_refusal c a s token len h hp (Or.inr (by omega))
  · exact literal_guard_refusal c a s token len h hp (Or.inl (by omega))

#print axioms literalTailCopy
end Lz4W.Paths.L
