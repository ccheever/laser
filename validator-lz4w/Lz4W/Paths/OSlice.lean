import Lz4W.Paths.OWords
import Lz4W.Paths.OBytes
import Lz4W.Paths.OAbstract

/-! [observed] Slice O consumes exactly the frozen offset checkpoint.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — offset validation and match departures.
-/
namespace Lz4W.Paths.O
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem route_offset_iff (c : Context) (cut : Cut) (a : Abstract.State) (s : State) :
    route c cut a s = .offset ↔ cut = .offset := by
  cases cut <;> simp [route]
  all_goals cases he : a.phase <;> simp
  all_goals rename_i off len
  all_goals
    by_cases hp : s.pc = pc c 152 <;>
      by_cases h16 : a.out.size + len + 16 ≤ c.args.cap <;>
        by_cases h32 : a.out.size + len + 32 ≤ c.args.cap <;>
          by_cases ho : 16 ≤ off <;>
            by_cases hin : a.pos + len + 32 ≤ c.args.n <;> simp [hp,h16,h32,ho,hin]

theorem offset_at (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .offset a s) : PathResult c .offset a s := by
  obtain ⟨token,hphase⟩ : ∃ token, a.phase = .offset token := by
    have hh := h.phase
    cases he : a.phase <;> simp_all [PhaseAt]
  have scalars := h.scalars
  simp only [Cursors] at scalars
  rcases scalars with ⟨h0,h1,h2,h3,h4,h5,h16,h17⟩
  have regs := h.phaseRegs
  simp only [PhaseRegs,hphase] at regs
  rcases regs with ⟨htoken,h6⟩
  have hn : c.args.n < 2^64 := by
    have hh := c.contract.srcNoWrap
    unfold NoWrap at hh
    omega
  have hc : c.args.cap < 2^64 := by
    have hh := c.contract.dstNoWrap
    unfold NoWrap at hh
    omega
  have hout : a.out.size < 2^64 := by have := h.capacity; omega
  have hsize : c.input.size = c.args.n := by simp [Context.input]
  let u := inputState c s a.pos
  have first : Segment c s u 3 := input_segment c s a.pos h.image h.location h0 h1 h.position hn
  by_cases havail : a.pos + 2 ≤ c.args.n
  · have hu : u.pc = pc c 111 := by
      simp [u,inputState,show ¬c.args.n-a.pos < 2 by omega]
    let off := (s.mem.readLE (ptr c.args.src a.pos) 2).toNat
    have hoff : off < 2^64 := by
      have hh := (s.mem.readLE (ptr c.args.src a.pos) 2).isLt
      dsimp only [off]
      omega
    have heq : off = c.input[a.pos].toNat + 256*c.input[a.pos+1].toNat :=
      offset_load_nat c a s h.source havail
    have hload : (u.mem.readLE (ptr c.args.src a.pos) 2).setWidth 64 = BitVec.ofNat 64 off := by
      apply BitVec.eq_of_toNat_eq
      simp [u,inputState,State.writeX,off,BitVec.toNat_setWidth]
    let v := offsetState c u a.pos a.out.size off
    have second : Segment c u v 5 := offset_segment c u a.pos a.out.size off
      (by simpa [u,inputState,State.writeX] using h.image) hu
      (by simpa +decide [u,inputState,State.writeX] using h0)
      (by simpa +decide [u,inputState,State.writeX] using h2)
      (by simpa +decide [u,inputState,State.writeX] using h4)
      hout hoff hload havail
    have prefix8 : Segment c s v 8 := segment_trans c s u v 3 5 first second
    by_cases bad : off = 0 ∨ a.out.size < off
    · have hnone : c.answer = none := by
        rw [← h.answer]
        apply resume_offset_invalid c.input c.args.cap a token hphase (by omega)
        simpa only [← heq] using bad
      exact exit_after_refusal c (if off = 0 then .offsetZero else .offsetHistory) .offset a s v 8 h prefix8
        (by simp [v,offsetState,bad]) rfl hnone (by unfold credit cutWeight; omega)
    · have hoffpos : 0 < off := by omega
      have hoffbound : off ≤ a.out.size := by omega
      have hv : v.pc = pc c 116 := by simp [v,offsetState,bad]
      let d := departState c v a.out.size off token
      have third : Segment c v d 5 := depart_segment c v a.out.size off token
        (by simpa [v,offsetState,u,inputState,State.writeX] using h.image) hv
        (by simpa +decide [v,offsetState,u,inputState,State.writeX] using h2)
        (by simp +decide [v,offsetState,State.writeX])
        (by simpa +decide [v,offsetState,u,inputState,State.writeX] using h6)
        hoffbound
      have prefix13 : Segment c s d 13 := segment_trans c s v d 8 5 prefix8 third
      let b : Abstract.State := {a with pos := a.pos+2, phase := .matchLength off (token%16)}
      have step1 : Abstract.step c.input c.args.cap a = b := by
        simp [Abstract.step,hphase,show a.pos+1 < c.input.size by omega,b,← heq]
      have answerb : Abstract.resume c.input c.args.cap b = c.answer := by
        rw [← step1,resume_offset_step c.input c.args.cap a token hphase,h.answer]
      by_cases hlong : token%16 = 15
      · have hb : LoopInv c .matchLength b d := {
          limits := h.limits
          position := havail
          capacity := h.capacity
          lastBound := h.lastBound
          location := by simp [AtCut,d,departState,hlong]
          phase := by simp [PhaseAt,b]
          guards := trivial
          scalars := by
            simp +decide [Cursors,b,d,departState,v,offsetState,u,inputState,State.writeX,
              h1,h2,h3,h4,h16,h17]
          phaseRegs := by
            simp +decide [PhaseRegs,b,hlong,hoffpos,hoffbound,d,departState,v,offsetState,
              u,inputState,State.writeX]
          source := by simpa [d,departState,v,offsetState,u,inputState,State.writeX] using h.source
          historyBytes := by simpa [b,d,departState,v,offsetState,u,inputState,State.writeX] using h.historyBytes
          image := by simpa [d,departState,v,offsetState,u,inputState,State.writeX] using h.image
          frame := frame_trans h.frame prefix13.frame
          abi := abi_trans h.abi prefix13.abi
          answer := answerb }
        exact Or.inl ⟨.matchLength,b,d,13,by decide,prefix13,hb,
          .cons a b b step1 (.refl b),
          by unfold credit cutWeight; dsimp only [b]; omega,
          by unfold credit cutWeight; dsimp only [b]; omega⟩
      · let t := shortState c d (token%16)
        have fourth : Segment c d t 2 := short_segment c d (token%16)
          (by simpa [d,departState,v,offsetState,u,inputState,State.writeX] using h.image)
          (by simp [d,departState,hlong])
          (by simp +decide [d,departState,State.writeX])
        have prefix15 : Segment c s t 15 := segment_trans c s d t 13 2 prefix13 fourth
        have nibble : token%16 < 16 := Nat.mod_lt _ (by decide)
        by_cases over : c.args.cap < token%16+4
        · let z := capacityState c t a.out.size (token%16+4)
          have fifth : Segment c t z 3 := capacity_segment c t a.out.size (token%16+4)
            (by simpa [t,shortState,d,departState,v,offsetState,u,inputState,State.writeX] using h.image)
            (by simp [t,shortState])
            (by simpa +decide [t,shortState,d,departState,v,offsetState,u,inputState,State.writeX] using h2)
            (by simpa +decide [t,shortState,d,departState,v,offsetState,u,inputState,State.writeX] using h3)
            (by simp +decide [t,shortState,State.writeX]) h.capacity hc (by omega)
          have prefix18 : Segment c s z 18 := segment_trans c s t z 15 3 prefix15 fifth
          have hnone : c.answer = none := by
            rw [← h.answer]
            exact resume_offset_length_over c.input c.args.cap a token hphase (by omega) over
          exact exit_after_refusal c .matchCapacity .offset a s z 18 h prefix18
            (by simp [z,capacityState,show c.args.cap-a.out.size < token%16+4 by omega])
            rfl hnone (by unfold credit cutWeight; omega)
        · have lenbound : token%16+4 ≤ c.args.cap := by omega
          let q : Abstract.State := {b with phase := .matchCopy off (token%16+4)}
          have step2 : Abstract.step c.input c.args.cap b = q := by
            simp [Abstract.step,b,q,Lz4Spec.readLength,hlong,show ¬token%16+4 > c.args.cap by omega]
          have hq : LoopInv c .matchCopy q t := {
            limits := h.limits
            position := havail
            capacity := h.capacity
            lastBound := h.lastBound
            location := by simp [AtCut,t,shortState]
            phase := by simp [PhaseAt,q]
            guards := by
              simp +decide [CutFacts,t,shortState,pc,ptr]
            scalars := by
              simp +decide [Cursors,q,b,t,shortState,d,departState,v,offsetState,u,inputState,State.writeX,
                h1,h2,h3,h4,h16,h17]
            phaseRegs := by
              have hmax := h.limits.2
              simp +decide [PhaseRegs,q,b,t,shortState,d,departState,v,offsetState,
                u,inputState,State.writeX,hoffpos,hoffbound,show 4 ≤ token%16+4 by omega,
                show token%16+4 ≤ Lz4Spec.maxBytes by omega,pc,ptr]
            source := by simpa [t,shortState,d,departState,v,offsetState,u,inputState,State.writeX] using h.source
            historyBytes := by simpa [q,b,t,shortState,d,departState,v,offsetState,u,inputState,State.writeX] using h.historyBytes
            image := by simpa [t,shortState,d,departState,v,offsetState,u,inputState,State.writeX] using h.image
            frame := frame_trans h.frame prefix15.frame
            abi := abi_trans h.abi prefix15.abi
            answer := by
              rw [← step2,resume_length_step c.input c.args.cap b off (token%16) rfl]
              exact answerb }
          exact Or.inl ⟨.matchCopy,q,t,15,by decide,prefix15,hq,
            .cons a b q step1 (.cons b q q step2 (.refl q)),
            by unfold credit cutWeight; dsimp only [q,b]; omega,
            by unfold credit cutWeight; dsimp only [q,b]; omega⟩
  · have hnone : c.answer = none := by
      rw [← h.answer]
      exact resume_offset_missing c.input c.args.cap a token hphase (by omega)
    exact exit_after_refusal c .offsetInput .offset a s u 3 h first
      (by simp [u,inputState,show c.args.n-a.pos < 2 by have := h.position; omega])
      rfl hnone (by unfold credit cutWeight; omega)

theorem offsetCheck : OffsetCheck := by
  intro c cut a s h hr
  have he := (route_offset_iff c cut a s).mp hr
  subst cut
  exact offset_at c a s h

end Lz4W.Paths.O
