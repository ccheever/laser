import Lz4W.Paths.TInvariant

/-! [observed] Slice T's theorem has exactly the frozen MatchTailCopy type.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — exact tail word refinement.
-/
namespace Lz4W.Paths.T
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

theorem tail_cut (c : Context) (cut : Cut) (a : Abstract.State) (s : State)
    (hr : route c cut a s = .matchTail) : cut = .matchCopy := by
  cases cut <;> try rfl
  all_goals simp only [route] at hr
  all_goals try contradiction
  all_goals cases he : a.phase <;> simp only [he] at hr <;> try contradiction
  all_goals split at hr <;> contradiction

theorem matchTailCopy : MatchTailCopy := by
  intro c cut a s h hr
  have hc := tail_cut c cut a s hr
  subst cut
  obtain ⟨off,len,ha⟩ : ∃ off len, a.phase = .matchCopy off len := by
    have hp := h.phase
    cases he : a.phase <;> simp_all only [PhaseAt,False.elim]
    exact ⟨_,_,rfl⟩
  have regs := h.phaseRegs
  rw [PhaseRegs,ha] at regs
  obtain ⟨ho,hh,hl,hlmax,h8,h9,h7,h10⟩ := regs
  by_cases fits : a.out.size+len ≤ c.args.cap
  · have setup : ∃ u prep, 0 < prep ∧ prep ≤ 7 ∧ Segment c s u prep ∧
        CopyRegs c a off len 0 u ∧ u.mem = s.mem ∧ u.pc = pc c 205 := by
      by_cases at152 : s.pc = pc c 152
      · have margin : c.args.cap < a.out.size+len+16 := by
          by_cases yes : a.out.size+len+16 ≤ c.args.cap
          · simp [route,ha,at152,yes] at hr
          · omega
        obtain ⟨u,seg,ur,um,up⟩ := start152 c a off len s h ha at152 fits margin
        exact ⟨u,3,by decide,by decide,seg,ur,um,up⟩
      · have at136 : s.pc = pc c 136 := h.location.resolve_right at152
        have margin : c.args.cap < a.out.size+len+32 := by
          by_cases yes : a.out.size+len+32 ≤ c.args.cap
          · by_cases wide : 16 ≤ off <;> simp [route,ha,at152,yes,wide] at hr
          · omega
        obtain ⟨u,seg,ur,um,up⟩ := start136 c a off len s h ha at136 fits margin
        exact ⟨u,7,by decide,by decide,seg,ur,um,up⟩
    obtain ⟨u,prep,prepPos,prepBound,first,ur,um,up⟩ := setup
    have ub : Prefix u.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len) a.out.size := by
      rw [um]
      exact prefix_append_match s.mem c.args.dst a.out off len
        (prefix_of_bytes s.mem c.args.dst a.out h.historyBytes)
    have ui : Placed c.base u.mem := by rw [um]; exact h.image
    obtain ⟨v,copies,copyBound,second,vr,vb,vpc⟩ := exact_copy c a off len u ho hh fits h.limits.2 ui up ur ub
    have vi : Placed c.base v.mem :=
      placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint ui second.frame
    obtain ⟨t,third,tr,tm,tpc⟩ := departure c a off len v h.position vr vi vpc
    have both : Segment c s v (prep+copies) := segment_trans c s u v prep copies first second
    have whole : Segment c s t (prep+copies+3) := segment_trans c s v t (prep+copies) 3 both third
    have output : bytes t.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len).size =
        a.out ++ Lz4Spec.matchBytes a.out off len := by rw [tm]; exact vb
    have countBound : prep+copies+3 ≤ 22+5*len := by omega
    have progress := match_step c.input c.args.cap a off len ha ho hh fits
    by_cases remains : a.pos < c.args.n
    · have inv := completed_invariant c a off len s t (prep+copies+3) h ha ho hh fits
        whole tr output remains (by simpa only [ite_eq_left remains] using tpc)
      refine Or.inl ⟨.token,afterMatch a off len,t,prep+copies+3,by omega,whole,inv,
        .cons a (afterMatch a off len) (afterMatch a off len) progress (.refl _),?_,?_⟩
      all_goals simp only [credit,cutWeight,afterMatch,ByteArray.size_append,Lz4Spec.matchBytes_size]
      all_goals omega
    · have atEnd : a.pos = c.args.n := by have := h.position; omega
      let b : Abstract.State := {(afterMatch a off len) with phase := .refuse}
      have inv : LoopInv c (.refused .matchAtEnd) b t := match_end_invariant c a off len s t
        (prep+copies+3) h ha ho hh fits whole output atEnd
        (by simpa only [ite_eq_right remains] using tpc)
      have lastStep : Abstract.step c.input c.args.cap (afterMatch a off len) = b := by
        apply step_refuse_at_end _ _ _ rfl
        simpa only [afterMatch,Context.input,bytes_size] using atEnd
      refine Or.inl ⟨.refused .matchAtEnd,b,t,prep+copies+3,by omega,whole,inv,
        .cons a (afterMatch a off len) b progress
          (.cons (afterMatch a off len) b b lastStep (.refl _)),?_,?_⟩
      all_goals simp only [credit,cutWeight,b,afterMatch,ByteArray.size_append,Lz4Spec.matchBytes_size]
      all_goals omega
  · have over : c.args.cap < a.out.size+len := by omega
    have at136 : s.pc = pc c 136 := by
      rcases h.location with at136 | at152
      · exact at136
      · obtain ⟨off',len',hphase,small,short,bounded⟩ := h.guards at152
        rw [ha] at hphase
        have eq : off = off' ∧ len = len' := Abstract.Phase.matchCopy.inj hphase
        obtain ⟨rfl,rfl⟩ := eq
        omega
    obtain ⟨t,seg,tm,tpc⟩ := capacity_refusal c a off len s h ha at136 over
    let b : Abstract.State := {a with phase := .refuse}
    have inv : LoopInv c (.refused .matchCapacity) b t := capacity_invariant c a off len s t h ha over seg tm tpc
    have progress : Abstract.step c.input c.args.cap a = b := by
      have invalid : off = 0 ∨ off > a.out.size ∨ a.out.size+len > c.args.cap := by omega
      simp only [Abstract.step,ha,invalid,ite_true,b]
    refine Or.inl ⟨.refused .matchCapacity,b,t,3,by decide,seg,inv,
      .cons a b b progress (.refl _),?_,?_⟩
    all_goals simp only [credit,cutWeight,b]
    all_goals omega

#print axioms matchTailCopy
end Lz4W.Paths.T
