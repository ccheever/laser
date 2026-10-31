import Lz4W.Paths.WFinish

/-! [observed] Assemble the W slice against the unchanged frozen interface.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — distance-at-least-16 match copy.
-/
namespace Lz4W.Paths.W
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
attribute [local simp] fin0 fin1 fin2 fin3 fin4 fin5 fin6 fin7 fin8 fin9 fin10 fin12 fin16 fin17

theorem wide_route (c : Context) (cut : Cut) (a : Abstract.State) (s : State)
    (hr : route c cut a s = .matchWide) :
    ∃ distance length, cut = .matchCopy ∧ a.phase = .matchCopy distance length ∧
      s.pc ≠ pc c 152 ∧ a.out.size + length + 32 ≤ c.args.cap ∧ 16 ≤ distance := by
  cases cut <;> try { simp only [route] at hr; contradiction }
  · cases he : a.phase <;> simp only [route, he] at hr <;> try contradiction
    split at hr <;> contradiction
  · cases he : a.phase <;> simp only [route, he] at hr <;> try contradiction
    rename_i distance length
    split at hr
    · split at hr <;> contradiction
    · rename_i hpc
      split at hr
      · rename_i hcap
        split at hr
        · rename_i hdist
          exact ⟨distance, length, rfl, rfl, hpc, hcap, hdist⟩
        · contradiction
      · contradiction


/-- [observed] The physical path, including entry guards and logical-end
restoration, preserves every scalar needed by the next shared checkpoint. -/
theorem wide_machine (c : Context) (a : Abstract.State) (s : State) (distance length : Nat)
    (inv : LoopInv c .matchCopy a s) (phase : a.phase = .matchCopy distance length)
    (start : s.pc = pc c 136) (capacity : a.out.size+length+32 ≤ c.args.cap)
    (distanceBound : 16 ≤ distance) :
    ∃ t k, 0 < k ∧ k ≤ 13+6*length ∧ Segment c s t k ∧
      t.pc = (if a.pos < c.args.n then pc c 19 else pc c 234) ∧
      t.x 2 = ptr c.args.dst (a.out.size+length) ∧
      (∀ r : Fin 31, r.val ≠ 2 → r.val ≠ 9 → r.val ≠ 10 → r.val ≠ 12 → t.x r = s.x r) ∧
      bytes t.mem c.args.dst (a.out.size+length) = output a.out distance length := by
  obtain ⟨h0,h1,h2,h3,h4,h5,h16,h17⟩ := inv.scalars
  have preg := inv.phaseRegs
  simp only [PhaseRegs, phase] at preg
  obtain ⟨positive, historyBound, length4, lengthMax, h8, h9, h7, h10⟩ := preg
  let p := prepare s
  obtain ⟨tr, ppc, pmem, p10, pkeep⟩ := prepare_properties c s a.out.size length distance
    start h2 h3 h7 h8 capacity ⟨distanceBound,historyBound⟩ inv.limits.2
  have first : Segment c s p 9 := trace_segment c _ s inv.image tr
  have pimage := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint inv.image first.frame
  have p2 : p.x 2 = ptr c.args.dst (a.out.size+0) := by
    rw [pkeep 2 (by decide) (by decide), h2, Nat.add_zero]
  have p9 : p.x 9 = ptr c.args.dst (a.out.size+0-distance) := by
    rw [pkeep 9 (by decide) (by decide), h9, Nat.add_zero]
  have emptyMatch : output a.out distance 0 = a.out := by
    apply ByteArray.ext_getElem (by simp [output])
    intro i hi hj
    exact ByteArray.getElem_append_left hj
  have phist : bytes p.mem c.args.dst (a.out.size+0) = output a.out distance 0 := by
    rw [Nat.add_zero, pmem, emptyMatch]
    exact inv.historyBytes
  obtain ⟨physical, u, k, low, high, positiveK, cost, loopSeg, upc, u2, u9, ukeep, ubytes⟩ :=
    wide_loop c a.out distance length 0 p pimage ppc distanceBound historyBound (by omega)
      capacity p2 p9 p10 phist
  have uimage := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint pimage loopSeg.frame
  have u0 : u.x 0 = ptr c.args.src a.pos := by
    rw [ukeep 0 (by decide) (by decide), pkeep 0 (by decide) (by decide), h0]
  have u1 : u.x 1 = ptr c.args.src c.args.n := by
    rw [ukeep 1 (by decide) (by decide), pkeep 1 (by decide) (by decide), h1]
  have last : Segment c u (finishCopy u) 4 := finishCopy_segment c u uimage a.pos upc u0 u1 inv.position
  obtain ⟨_, tpc, tmem, t2, tkeep⟩ := finishCopy_properties c u a.pos upc u0 u1 inv.position
  have both := segment_trans c s p u 9 k first loopSeg
  refine ⟨finishCopy u, 9+k+4, by omega, by omega,
    segment_trans c s u (finishCopy u) (9+k) 4 both last, tpc, ?_, ?_, ?_⟩
  · rw [t2, ukeep 10 (by decide) (by decide)]
    exact p10
  · intro r hr2 hr9 hr10 hr12
    rw [tkeep r hr2, ukeep r hr2 hr9, pkeep r hr10 hr12]
  · rw [tmem]
    exact discard_suffix a.out distance length physical u.mem c.args.dst low ubytes


/-- [observed] The complete frozen W obligation, with no added premise. -/
theorem matchWideCopy : MatchWideCopy := by
  intro c cut a s inv routeWide
  obtain ⟨distance,length,rfl,phase,notSmall,capacity,distanceBound⟩ := wide_route c cut a s routeWide
  have start : s.pc = pc c 136 := inv.location.resolve_right notSmall
  have preg := inv.phaseRegs
  simp only [PhaseRegs, phase] at preg
  obtain ⟨positive, historyBound, length4, lengthMax, h8, h9, h7, h10⟩ := preg
  obtain ⟨t,k,kpos,kbound,seg,tpc,t2,keep,hist⟩ :=
    wide_machine c a s distance length inv phase start capacity distanceBound
  obtain ⟨h0,h1,h2,h3,h4,h5,h16,h17⟩ := inv.scalars
  have hx5 : s.x 5 = ptr c.args.dst a.out.size := by simpa [phase] using h5
  have source : bytes t.mem c.args.src c.args.n = c.input :=
    (source_of_frame c.contract.srcNoWrap c.contract.dataDisjoint seg.frame).trans inv.source
  have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint inv.image seg.frame
  have frame := frame_trans inv.frame seg.frame
  have abi := abi_trans inv.abi seg.abi
  let b := Abstract.head a.pos (output a.out distance length) (some a.out.size)
  have completed : Abstract.step c.input c.args.cap a = b := by
    simp only [Abstract.step, phase]
    have invalid : ¬(distance = 0 ∨ distance > a.out.size ∨ a.out.size+length > c.args.cap) := by omega
    simp only [invalid, ↓reduceIte]
    rfl
  have resume : Abstract.resume c.input c.args.cap a = Abstract.resume c.input c.args.cap b := by
    simp only [Abstract.resume, Abstract.walk, phase, completed,
      show b.phase = .token from rfl]
  have abstractSteps : Abstract.Steps c.input c.args.cap a b :=
    .cons a b b completed (.refl b)
  have bsize : b.out.size = a.out.size+length := by simp [b, Abstract.head]
  have bpos : b.pos = a.pos := rfl
  have blast : ∀ start, b.lastMatch = some start → 0 < start ∧ start ≤ b.out.size := by
    intro start he
    have eq : a.out.size = start := Option.some.inj he
    rw [← eq, bsize]
    omega
  have bhist : bytes t.mem c.args.dst b.out.size = b.out := by
    simpa only [b, Abstract.head, output_size] using hist
  by_cases more : a.pos < c.args.n
  · have next : LoopInv c .token b t := {
      limits := inv.limits
      position := bpos ▸ inv.position
      capacity := by rw [bsize]; omega
      lastBound := blast
      location := by simpa [AtCut, more] using tpc
      phase := by trivial
      guards := more
      scalars := by
        change t.x 0 = ptr c.args.src a.pos ∧ t.x 1 = ptr c.args.src c.args.n ∧
          t.x 2 = ptr c.args.dst b.out.size ∧ t.x 3 = ptr c.args.dst c.args.cap ∧
          t.x 4 = c.args.dst ∧ t.x 5 = ptr c.args.dst a.out.size ∧
          t.x 16 = ptr c.args.src (c.args.n-17) ∧ t.x 17 = ptr c.args.dst (c.args.cap-32)
        refine ⟨?_,?_,?_,?_,?_,?_,?_,?_⟩
        · rw [keep 0 (by decide) (by decide) (by decide) (by decide)]; exact h0
        · rw [keep 1 (by decide) (by decide) (by decide) (by decide)]; exact h1
        · rw [bsize]; exact t2
        · rw [keep 3 (by decide) (by decide) (by decide) (by decide)]; exact h3
        · rw [keep 4 (by decide) (by decide) (by decide) (by decide)]; exact h4
        · rw [keep 5 (by decide) (by decide) (by decide) (by decide)]; exact hx5
        · rw [keep 16 (by decide) (by decide) (by decide) (by decide)]; exact h16
        · rw [keep 17 (by decide) (by decide) (by decide) (by decide)]; exact h17
      phaseRegs := by trivial
      source := source
      historyBytes := bhist
      image := image
      frame := frame
      abi := abi
      answer := resume.symm.trans inv.answer }
    apply Or.inl
    refine ⟨.token,b,t,k,kpos,seg,next,abstractSteps,?_,?_⟩
    · simp only [credit, cutWeight, bpos, bsize]
      omega
    · simp only [credit, cutWeight, bpos, bsize]
      omega
  · let r : Abstract.State := {b with phase := .refuse}
    have endPos : a.pos = c.args.n := by have := inv.position; omega
    have inputSize : c.input.size = c.args.n := by simp [Context.input]
    have stopped : Abstract.step c.input c.args.cap b = r := by
      simp [Abstract.step, b, Abstract.head, endPos, inputSize, r]
    have atEnd : Abstract.resume c.input c.args.cap b = none :=
      resume_head_at_end c.input c.args.cap a.pos (output a.out distance length) (some a.out.size)
        (by simp [inputSize, endPos])
    have answer : c.answer = none := inv.answer.symm.trans (resume.trans atEnd)
    have next : LoopInv c (.refused .matchAtEnd) r t := {
      limits := inv.limits
      position := bpos ▸ inv.position
      capacity := by change b.out.size ≤ c.args.cap; rw [bsize]; omega
      lastBound := blast
      location := by simpa [AtCut, more] using tpc
      phase := by trivial
      guards := by trivial
      scalars := by trivial
      phaseRegs := by trivial
      source := source
      historyBytes := bhist
      image := image
      frame := frame
      abi := abi
      answer := by simp [Abstract.resume, Abstract.walk, r, answer] }
    apply Or.inl
    refine ⟨.refused .matchAtEnd,r,t,k,kpos,seg,next,
      .cons a b r completed (.cons b r r stopped (.refl r)),?_,?_⟩
    · change credit c (.refused .matchAtEnd) b < credit c .matchCopy a
      simp only [credit, cutWeight, bpos, bsize]
      omega
    · change k + credit c (.refused .matchAtEnd) b ≤ credit c .matchCopy a
      simp only [credit, cutWeight, bpos, bsize]
      omega

#print axioms wide_route
#print axioms wide_machine
#print axioms matchWideCopy
end Lz4W.Paths.W
