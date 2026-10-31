import Lz4W.Paths.LReady
import Lz4W.Paths.LWildLoop
import Lz4W.Paths.LRestore

/-! [observed] Slice L's literal wild32 path, at its frozen type.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — literal wild copy.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem literalWildCopy : LiteralWildCopy := by
  intro c cut a s h hr
  have hc := literal_route_cut c cut a s (Or.inl hr)
  subst cut
  obtain ⟨token,len,hp⟩ : ∃ token len, a.phase = .literalCopy token len := by
    have hf := h.phase
    cases he : a.phase <;> simp_all [PhaseAt]
  have margin : a.pos+len+32 ≤ c.args.n ∧ a.out.size+len+32 ≤ c.args.cap := by
    by_cases hg : a.pos+len+32 ≤ c.args.n ∧ a.out.size+len+32 ≤ c.args.cap
    · exact hg
    · simp [route,hp,hg] at hr
  have hin : a.pos+len ≤ c.args.n := by omega
  have hout : a.out.size+len ≤ c.args.cap := by omega
  obtain ⟨u,su,hu,upc,u7,u10,u11,ulive⟩ := literal_ready c a s token len h hp hin hout
  have upc' : u.pc = pc c 77 := by simpa [margin] using upc
  obtain ⟨v,k,done,hd,hdb,hkp,hkb,sv,hv,vpc⟩ := literal_wild_loop c a u u 0 len
    hu upc' u10 (by omega) margin.1 margin.2
  obtain ⟨t,st,ht,tpc⟩ := literal_wild_depart c a u v done len hv vpc u10 u11 hd
  have whole := segment_trans c s v t (13+k) 3 (segment_trans c s u v 13 k su sv) st
  apply literal_success_result c a s t token len len (13+k+3) h hp hin hout whole
    (by omega) (by omega) ht.memory (Nat.le_refl _) ht.x0 ht.x2
  · intro r hr'
    apply (ht.stable r ?_).trans (ulive r hr')
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hr' ⊢
    omega
  · simpa only [show ¬a.pos+len = c.args.n by omega,↓reduceIte] using tpc
  · intro he; omega

#print axioms literalWildCopy
end Lz4W.Paths.L
