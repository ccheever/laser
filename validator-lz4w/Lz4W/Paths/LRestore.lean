import Lz4W.Paths.LCopyMemory

/-! [inferred] Both physical literal strategies restore the same logical
transition and pay the shared credit from that transition.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — literal path departures.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem literal_success_result (c : Context) (a : Abstract.State) (s t : State)
    (token len copied k : Nat) (h : LoopInv c .literalCopy a s)
    (hp : a.phase = .literalCopy token len)
    (hin : a.pos+len ≤ c.args.n) (hout : a.out.size+len ≤ c.args.cap)
    (hs : Segment c s t k) (hk : 0 < k) (hkb : k ≤ len+30)
    (hm : LiteralMemory c a t.mem copied) (hcopied : len ≤ copied)
    (hx0 : t.x 0 = ptr c.args.src (a.pos+len))
    (hx2 : t.x 2 = ptr c.args.dst (a.out.size+len))
    (hlive : ∀ r : Fin 31, r.val ∈ [1,3,4,5,6,16,17] → t.x r = s.x r)
    (hpc : t.pc = if a.pos+len = c.args.n then pc c 236 else pc c 108)
    (hx7 : a.pos+len = c.args.n → t.x 7 = BitVec.ofNat 64 (min 15 len)) :
    PathResult c .literalCopy a s := by
  have hsize : c.input.size = c.args.n := by simp [Context.input]
  have hlsize : (c.input.extract a.pos (a.pos+len)).size = len := by
    simp only [ByteArray.size_extract, hsize, Nat.min_eq_left hin]
    omega
  let b : Abstract.State :=
    { pos := a.pos+len
      out := a.out ++ c.input.extract a.pos (a.pos+len)
      lastMatch := a.lastMatch
      phase := if a.pos+len = c.args.n then .endCheck len else .offset token }
  let next : Cut := if a.pos+len = c.args.n then .endCheck else .offset
  have hbsize : b.out.size = a.out.size+len := by simp [b,hlsize]
  have hstep : Abstract.step c.input c.args.cap a = b := by
    simp only [Abstract.step,hp,hsize,show ¬a.pos+len > c.args.n by omega, ↓reduceIte,
      hlsize,show ¬a.out.size+len > c.args.cap by omega]
    rfl
  have hf := frame_trans h.frame hs.frame
  have hl1 := hlive 1 (by decide)
  have hl3 := hlive 3 (by decide)
  have hl4 := hlive 4 (by decide)
  have hl5 := hlive 5 (by decide)
  have hl6 := hlive 6 (by decide)
  have hl16 := hlive 16 (by decide)
  have hl17 := hlive 17 (by decide)
  have hregs : tokenLength token len ∧ len ≤ Lz4Spec.maxBytes ∧
      s.x 6 = BitVec.ofNat 64 token ∧ s.x 7 = BitVec.ofNat 64 len := by
    simpa only [PhaseRegs,hp] using h.phaseRegs
  obtain ⟨h0,h1,h2,h3,h4,h5,h16,h17⟩ := h.scalars
  have hi : LoopInv c next b t := by
    refine ⟨h.limits,hin,?_,?_,?_,?_,?_,?_,?_,?_,?_,?_,hf,abi_trans h.abi hs.abi,?_⟩
    · simpa only [hbsize] using hout
    · intro start he
      have hh := h.lastBound start he
      exact ⟨hh.1,by rw [hbsize]; omega⟩
    · by_cases final : a.pos+len = c.args.n <;>
        simpa [next,final,AtCut] using hpc
    · by_cases final : a.pos+len = c.args.n <;> simp [next,b,final,PhaseAt]
    · by_cases final : a.pos+len = c.args.n <;> simp [next,b,final,CutFacts]
    · have hs5 : s.x 5 = ptr c.args.dst (a.lastMatch.getD 0) := by
        simpa only [hp] using h5
      by_cases final : a.pos+len = c.args.n <;>
        simp [Cursors,next,b,final,hlsize,hsize,hx0,hx2,hl1,h1,hl3,h3,hl4,h4,
          hl5,hs5,hl16,h16,hl17,h17]
      all_goals congr 2 <;> omega
    · by_cases final : a.pos+len = c.args.n
      · simpa [b,final,PhaseRegs] using hx7 final
      · simp [b,final,PhaseRegs,hregs.1.1,hl6,hregs.2.2.1]
    · exact source_of_frame c.contract.srcNoWrap c.contract.dataDisjoint hf
    · simpa only [hbsize] using literalMemory_finish c a t.mem copied len hm hcopied hin
    · exact placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint c.contract.placed hf
    · rw [←hstep]
      exact (resume_literal_step c.input c.args.cap a token len hp).trans h.answer
  refine Or.inl ⟨next,b,t,k,hk,hs,hi,.cons a b b hstep (.refl b),?_,?_⟩
  all_goals
    unfold credit
    have hpos : b.pos = a.pos+len := rfl
    rw [hpos,hbsize]
    by_cases final : a.pos+len = c.args.n <;> simp only [next,final,↓reduceIte,cutWeight] <;> omega

end Lz4W.Paths.L
