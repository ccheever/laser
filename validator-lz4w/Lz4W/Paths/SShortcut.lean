import Lz4W.Paths.SLiteral
import Lz4W.Paths.SSegments
import Lz4W.Paths.SMatch

/-! [observed] Slice S: the complete shortcut, including invalid offsets,
long lengths, small offsets, and sequential speculative match writes.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — restore the frozen shared invariant.
-/
namespace Lz4W.Paths.S
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

theorem shortRunShortcut : ShortRunShortcut := by
  intro c cut a s h hr
  have cutEq := (route_shortcut_iff c cut a s).mp hr
  subst cut
  obtain ⟨token,len,hphase,hlen,hin,hcap⟩ := h.guards
  have cap64 : c.args.cap < 2^64 := by
    have hn := c.contract.dstNoWrap
    unfold NoWrap at hn
    omega
  have regs : tokenLength token len ∧ len ≤ Lz4Spec.maxBytes ∧
      s.x 6 = BitVec.ofNat 64 token ∧ s.x 7 = BitVec.ofNat 64 len := by
    simpa only [PhaseRegs, hphase] using h.phaseRegs
  obtain ⟨h0,h1,h2,h3,h4,h5,h16,h17⟩ := h.scalars
  let l := literalState c.input a token len
  let b := offsetState c.input l token
  let off := offsetValue c.input (a.pos+len)
  let u := literalExec s
  let v := guardExec u
  have lstep : Abstract.step c.input c.args.cap a = l :=
    literal_step _ _ a token len hphase (by simp only [input_size]; omega) (by omega)
  have bstep : Abstract.step c.input c.args.cap l = b :=
    offset_step _ _ l token rfl (by dsimp [l, literalState]; simp only [input_size]; omega)
  have bphase : b.phase = .matchLength off (token%16) := rfl
  have bsize : b.out.size = a.out.size+len := by
    dsimp only [b, offsetState, l]
    exact literal_size _ _ _ _ (by simp only [input_size]; omega)
  have bpos : b.pos = a.pos+len+2 := rfl
  have bcap : b.out.size+18 ≤ c.args.cap := by rw [bsize]; omega
  have bwithin : b.pos < c.args.n := by rw [bpos]; omega
  have blast : ∀ start, b.lastMatch = some start → 0 < start ∧ start ≤ b.out.size := by
    intro start hs
    have ht := h.lastBound start hs
    rw [bsize]
    omega
  have ar0 := resume_phase_step c.input c.args.cap a (by simp [hphase, phaseRank])
  have ar1 := resume_phase_step c.input c.args.cap l (by simp [l, literalState, phaseRank])
  rw [lstep] at ar0
  rw [bstep] at ar1
  have bans : Abstract.resume c.input c.args.cap b = Abstract.resume c.input c.args.cap a := ar1.trans ar0
  have bsteps : Abstract.Steps c.input c.args.cap a b :=
    .cons a l b lstep (.cons l b b bstep (.refl b))
  have su : Segment c s u 6 := literal_segment c a s h token len hphase hlen hin hcap
  obtain ⟨upc,uhist,u0,u2,u8,u12,uother⟩ := literal_facts c a s h token len hphase hlen hin hcap
  have ui : Placed c.base u.mem :=
    placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint h.image su.frame
  have uv : Segment c u v 3 := guard_segment c u ui upc
  have sv : Segment c s v 9 := segment_trans c s u v 6 3 su uv
  have vx : v.x = u.x := (guard_unchanged u).1
  have vm : v.mem = u.mem := (guard_unchanged u).2
  have vhist : bytes v.mem c.args.dst b.out.size = b.out := by rw [vm]; exact uhist
  have vi : Placed c.base v.mem :=
    placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint h.image sv.frame
  have offBound : off < 65536 := offset_bound _ _
  have outBound : b.out.size < 2^64 := by
    have hb := c.contract.dstNoWrap
    unfold NoWrap at hb
    omega
  have vpc : v.pc = if off = 0 ∨ b.out.size < off then pc c 234 else pc c 35 := by
    rw [guard_pc u off b.out.size u8 u12 (by omega) outBound, upc]
    split <;> simp [pc, ptr, BitVec.add_assoc]
  by_cases invalid : off = 0 ∨ b.out.size < off
  · obtain ⟨d,dsteps,dphase,dpos,dprogress,dout,dlast,dans⟩ :=
      invalid_match c.input c.args.cap b off (token%16) bphase (by simp only [input_size]; omega) invalid
    let why : Refusal := if off = 0 then .offsetZero else .offsetHistory
    have hd : LoopInv c (.refused why) d v := by
      apply restore c .shortcut (.refused why) a d s v 9 h sv
      · simpa only [input_size] using dpos
      · rw [dout]; omega
      · intro start he
        rw [dlast] at he
        have hx := blast start he
        rw [dout]
        exact hx
      · simpa only [AtCut, invalid, ite_true] using vpc
      · simp only [PhaseAt, dphase]
      · trivial
      · trivial
      · simp only [PhaseRegs, dphase]
      · rw [dout]; exact vhist
      · exact dans.trans bans
    have pay := shortcut_credit c a d (.refused why) 9 h.position hd.position hd.capacity
      (by rw [bpos] at dprogress; omega) (by rw [dout,bsize]; omega) (by decide)
    exact Or.inl ⟨.refused why,d,v,9,by decide,sv,hd,steps_trans bsteps dsteps,pay.1,pay.2⟩
  · have validOff : 0 < off ∧ off ≤ b.out.size := by omega
    have vloc : v.pc = pc c 35 := by simpa only [invalid, ite_false] using vpc
    let w := setupExec v
    have vw : Segment c v w 5 := setup_segment c v vi vloc
    have sw : Segment c s w 14 := segment_trans c s v w 9 5 sv vw
    obtain ⟨w9,w7,w5,wother⟩ := setup_regs v
    have w0 : w.x 0 = ptr c.args.src b.pos := by rw [wother 0 (by decide) (by decide) (by decide),vx]; exact u0
    have w1 : w.x 1 = ptr c.args.src c.args.n := by
      rw [wother 1 (by decide) (by decide) (by decide),vx,uother 1 (by decide) (by decide) (by decide) (by decide)]; exact h1
    have w2 : w.x 2 = ptr c.args.dst b.out.size := by rw [wother 2 (by decide) (by decide) (by decide),vx]; exact u2
    have w3 : w.x 3 = ptr c.args.dst c.args.cap := by
      rw [wother 3 (by decide) (by decide) (by decide),vx,uother 3 (by decide) (by decide) (by decide) (by decide)]; exact h3
    have w4 : w.x 4 = c.args.dst := by
      rw [wother 4 (by decide) (by decide) (by decide),vx,uother 4 (by decide) (by decide) (by decide) (by decide)]; exact h4
    have w5v : w.x 5 = ptr c.args.dst b.out.size := by rw [w5,vx]; exact u2
    have w6 : w.x 6 = BitVec.ofNat 64 token := by
      rw [wother 6 (by decide) (by decide) (by decide),vx,uother 6 (by decide) (by decide) (by decide) (by decide)]; exact regs.2.2.1
    have w8 : w.x 8 = BitVec.ofNat 64 off := by rw [wother 8 (by decide) (by decide) (by decide),vx]; exact u8
    have w9v : w.x 9 = ptr c.args.dst (b.out.size-off) := by
      rw [w9,vx,u2,u8]
      exact ptr_sub _ _ _ validOff.2
    have w7v : w.x 7 = BitVec.ofNat 64 (token%16) := by
      rw [w7,vx,uother 6 (by decide) (by decide) (by decide) (by decide),regs.2.2.1]
      exact mask15 token
    have w16 : w.x 16 = ptr c.args.src (c.args.n-17) := by
      rw [wother 16 (by decide) (by decide) (by decide),vx,uother 16 (by decide) (by decide) (by decide) (by decide)]; exact h16
    have w17 : w.x 17 = ptr c.args.dst (c.args.cap-32) := by
      rw [wother 17 (by decide) (by decide) (by decide),vx,uother 17 (by decide) (by decide) (by decide) (by decide)]; exact h17
    have wcursors : Cursors c .matchLength b w := by
      simpa only [Cursors,bphase] using And.intro w0 (And.intro w1 (And.intro w2 (And.intro w3 (And.intro w4 (And.intro w5v (And.intro w16 w17))))))
    have whist : bytes w.mem c.args.dst b.out.size = b.out := by rw [setup_mem]; exact vhist
    have wpc : w.pc = if token%16 = 15 then pc c 123 else pc c 40 := by
      have v6 : v.x 6 = BitVec.ofNat 64 token := by
        rw [vx,uother 6 (by decide) (by decide) (by decide) (by decide)]; exact regs.2.2.1
      rw [setup_pc v token v6, vloc]
      split <;> simp [pc,ptr,BitVec.add_assoc]
    by_cases long : token%16 = 15
    · have hw : LoopInv c .matchLength b w := by
        apply restore c .shortcut .matchLength a b s w 14 h sw
        · omega
        · omega
        · exact blast
        · simpa only [AtCut,long,ite_true] using wpc
        · simp only [PhaseAt,bphase]
        · trivial
        · exact wcursors
        · simpa only [PhaseRegs,bphase] using And.intro long (And.intro validOff.1 (And.intro validOff.2 (And.intro w8 w9v)))
        · exact whist
        · exact bans
      have pay := shortcut_credit c a b .matchLength 14 h.position hw.position hw.capacity
        (by rw [bpos]; omega) (by rw [bsize]; omega) (by decide)
      exact Or.inl ⟨.matchLength,b,w,14,by decide,sw,hw,bsteps,pay.1,pay.2⟩
    · have nibble : token%16 < 15 := by have := Nat.mod_lt token (by decide : 0 < 16); omega
      let d := shortState b off token
      let t := shortExec w
      have dsize : d.out.size = b.out.size := rfl
      have dpos : d.pos = b.pos := rfl
      have dstep : Abstract.step c.input c.args.cap b = d :=
        short_step _ _ b off token bphase nibble (by omega)
      have dans : Abstract.resume c.input c.args.cap d = Abstract.resume c.input c.args.cap a := by
        have he := resume_phase_step c.input c.args.cap b (by simp [bphase,phaseRank])
        rw [dstep] at he
        exact he.trans bans
      have dsteps : Abstract.Steps c.input c.args.cap a d :=
        steps_trans bsteps (.cons b d d dstep (.refl d))
      have wloc : w.pc = pc c 40 := by simpa only [long,ite_false] using wpc
      have wi : Placed c.base w.mem :=
        placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint h.image sw.frame
      have wt : Segment c w t 4 := short_segment c w wi wloc
      have st : Segment c s t 18 := segment_trans c s w t 14 4 sw wt
      obtain ⟨t7,t10,tother⟩ := short_regs w
      have t0 : t.x 0 = ptr c.args.src d.pos := (tother 0 (by decide) (by decide)).trans w0
      have t1 : t.x 1 = ptr c.args.src c.args.n := (tother 1 (by decide) (by decide)).trans w1
      have t2 : t.x 2 = ptr c.args.dst d.out.size := (tother 2 (by decide) (by decide)).trans w2
      have t3 : t.x 3 = ptr c.args.dst c.args.cap := (tother 3 (by decide) (by decide)).trans w3
      have t4 : t.x 4 = c.args.dst := (tother 4 (by decide) (by decide)).trans w4
      have t5 : t.x 5 = ptr c.args.dst d.out.size := (tother 5 (by decide) (by decide)).trans w5v
      have t8 : t.x 8 = BitVec.ofNat 64 off := (tother 8 (by decide) (by decide)).trans w8
      have t9 : t.x 9 = ptr c.args.dst (d.out.size-off) := (tother 9 (by decide) (by decide)).trans w9v
      have t16 : t.x 16 = ptr c.args.src (c.args.n-17) := (tother 16 (by decide) (by decide)).trans w16
      have t17 : t.x 17 = ptr c.args.dst (c.args.cap-32) := (tother 17 (by decide) (by decide)).trans w17
      have t7v : t.x 7 = BitVec.ofNat 64 (token%16+4) := by
        rw [t7,w7v,BitVec.ofNat_add]; rfl
      have t10v : t.x 10 = ptr c.args.dst (d.out.size+(token%16+4)) := by
        rw [t10,w2,w7v,dsize]
        simp [ptr,BitVec.ofNat_add,BitVec.add_assoc]
      have tcursors : Cursors c .matchCopy d t := by
        exact ⟨t0,t1,t2,t3,t4,t5,t16,t17⟩
      have thist : bytes t.mem c.args.dst d.out.size = d.out := by rw [short_mem]; exact whist
      have tpc : t.pc = if off < 8 then pc c 152 else pc c 44 := by
        rw [short_pc w off w8 offBound,wloc]
        split <;> simp [pc,ptr,BitVec.add_assoc]
      by_cases small : off < 8
      · have ht : LoopInv c .matchCopy d t := by
          apply restore c .shortcut .matchCopy a d s t 18 h st
          · exact Nat.le_of_lt bwithin
          · omega
          · exact blast
          · exact Or.inr (by simpa only [small,ite_true] using tpc)
          · trivial
          · intro _; exact ⟨off,token%16+4,rfl,small,by omega,by omega⟩
          · exact tcursors
          · exact ⟨validOff.1,validOff.2,by omega,by unfold Lz4Spec.maxBytes; omega,t8,t9,t7v,fun _ => t10v⟩
          · exact thist
          · exact dans
        have pay := shortcut_credit c a d .matchCopy 18 h.position ht.position ht.capacity
          (by change a.pos+2 ≤ b.pos; rw [bpos]; omega) (by change a.out.size ≤ b.out.size; rw [bsize]; omega) (by decide)
        exact Or.inl ⟨.matchCopy,d,t,18,by decide,st,ht,dsteps,pay.1,pay.2⟩
      · let e := matchedState d off (token%16+4)
        let q := matchExec t
        have elen : token%16+4 ≤ 18 := by omega
        have estep : Abstract.step c.input c.args.cap d = e :=
          match_step _ _ d off (token%16+4) rfl validOff.1 validOff.2 (by omega)
        have esize : e.out.size = b.out.size+(token%16+4) := by simp [e,matchedState,d,shortState]
        have ti : Placed c.base t.mem :=
          placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint h.image st.frame
        have tloc : t.pc = pc c 44 := by simpa only [small,ite_false] using tpc
        have tq : Segment c t q 8 := match_segment c t b.out.size off ti tloc t2 t9 bcap
        have sq : Segment c s q 26 := segment_trans c s t q 18 8 st tq
        obtain ⟨q2,qother⟩ := match_regs t
        have ehist : bytes q.mem c.args.dst e.out.size = e.out := by
          rw [match_mem t c.args.dst b.out.size off t2 t9]
          exact match18_take t.mem c.args.dst b.out off (token%16+4) (by omega) validOff.2 elen
            (by omega) thist
        have eans : Abstract.resume c.input c.args.cap e = Abstract.resume c.input c.args.cap a := by
          have he := resume_phase_step c.input c.args.cap d (by simp [d,shortState,phaseRank])
          rw [estep] at he
          exact he.trans dans
        have he : LoopInv c .token e q := by
          apply restore c .shortcut .token a e s q 26 h sq
          · exact Nat.le_of_lt bwithin
          · rw [esize]; omega
          · intro start hs
            have heq : start = b.out.size := by simpa [e,matchedState,d,shortState] using hs.symm
            rw [heq,esize]
            omega
          · change q.pc = pc c 19
            rw [match_pc,tloc]
            simp [pc,ptr,BitVec.add_assoc]
          · trivial
          · exact bwithin
          · exact ⟨(qother 0 (by decide) (by decide) (by decide)).trans t0,
              (qother 1 (by decide) (by decide) (by decide)).trans t1,
              q2.trans (by simpa only [dsize,esize] using t10v),
              (qother 3 (by decide) (by decide) (by decide)).trans t3,
              (qother 4 (by decide) (by decide) (by decide)).trans t4,
              (qother 5 (by decide) (by decide) (by decide)).trans t5,
              (qother 16 (by decide) (by decide) (by decide)).trans t16,
              (qother 17 (by decide) (by decide) (by decide)).trans t17⟩
          · trivial
          · exact ehist
          · exact eans
        have pay := shortcut_credit c a e .token 26 h.position he.position he.capacity
          (by change a.pos+2 ≤ b.pos; rw [bpos]; omega) (by rw [esize,bsize]; omega) (by decide)
        exact Or.inl ⟨.token,e,q,26,by decide,sq,he,
          steps_trans dsteps (.cons d e e estep (.refl e)),pay.1,pay.2⟩

end Lz4W.Paths.S
