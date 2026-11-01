import Lz4W.Paths.PRepeat

/-! [inferred] Rejoin the common parse invariant after a correct match copy.
This is shared local glue for P's strategies; it advances the frozen abstract
machine and pays the existing slice credit.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — discard speculative suffixes on rejoining.
-/
namespace Lz4W.Paths.P
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000

def Stable (s t : State) : Prop :=
  ∀ r : Fin 31, r.val = 0 ∨ r.val = 1 ∨ r.val = 3 ∨ r.val = 4 ∨
    r.val = 5 ∨ r.val = 16 ∨ r.val = 17 → t.x r = s.x r

theorem stable_refl (s : State) : Stable s s := by intro r _; rfl

theorem stable_trans {s t u : State} (h : Stable s t) (g : Stable t u) : Stable s u := by
  intro r hr
  exact (g r hr).trans (h r hr)

theorem kept_stable {s t : State} (h : Kept s t) : Stable s t := by
  intro r hr
  exact h r (by omega) (by omega) (by omega) (by omega) (by omega)

def doneWords (s : State) : State := execWords [231,232,233] s

theorem done_registers (s : State) :
    (doneWords s).x 2 = s.x 10 ∧ (doneWords s).mem = s.mem ∧ Stable s (doneWords s) := by
  refine ⟨?_, ?_, ?_⟩
  · simp +decide +instances [doneWords, execWords, Machine.execWords, pword, execLogical, execAdd,
      operand, shift, State.read, State.write, Width.bits, State.readX, State.writeX]
  · simp +decide +instances [doneWords, execWords, Machine.execWords, pword, execLogical, execAdd,
      State.write, State.writeX, Width.bits]
  · intro r hr
    have h2 : r.val ≠ 2 := by omega
    simp +decide +instances [doneWords, execWords, Machine.execWords, pword, execLogical, execAdd,
      State.write, State.writeX, Width.bits, h2]

theorem done_segment (c : Context) (s : State)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 231) :
    Segment c s (doneWords s) 3 := by
  apply segment_execWords c [231,232,233] s hp
  simp only [WordTrace, Machine.WordsSafe, and_assoc]
  refine ⟨by decide, hpc, access_none rfl, by decide, ?_, access_none rfl,
    by decide, ?_, access_none rfl, trivial⟩ <;>
    simp +decide [pword, hpc, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]

theorem done_pc (s : State) :
    (doneWords s).pc = if (s.x 0).toNat < (s.x 1).toNat
      then s.pc + BitVec.ofInt 64 (-848) else s.pc + 12 := by
  simp +decide +instances [doneWords, execWords, Machine.execWords, pword, execLogical, execAdd,
    operand, shift, State.read, State.write, Width.bits, State.readX, State.writeX,
    BitVec.add_assoc]
  change (if condition (addWithCarry (s.x 0) (~~~s.x 1) true).2 3 = true
    then s.pc + BitVec.ofInt 64 (-848) else s.pc + 12) = _
  rw [Machine.condition_lo]
  simp

theorem match_done (c : Context) (a : Abstract.State) (s t : State) (off len k : Nat)
    (h : LoopInv c .matchCopy a s) (phase : a.phase = .matchCopy off len)
    (fits : a.out.size + len ≤ c.args.cap)
    (copy : Segment c s t k) (bound : k ≤ 8 * len + 100)
    (wherePC : t.pc = pc c 231) (bytes : Prefix c.args.dst a.out off len t.mem)
    (keep : Stable s t) (endPtr : t.x 10 = ptr c.args.dst (a.out.size + len)) :
    PathResult c .matchCopy a s := by
  have position := h.position
  have regs := h.phaseRegs
  rw [PhaseRegs, phase] at regs
  obtain ⟨offPos, offBound, lenMin, lenMax, reg8, reg9, reg7, _⟩ := regs
  have cur := h.scalars
  change _ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _ ∧ _ at cur
  obtain ⟨src, srcEnd, dst, dstEnd, dstBase, matchStart, srcFast, dstFast⟩ := cur
  let b : Abstract.State := {a with
    out := a.out ++ Lz4Spec.matchBytes a.out off len
    lastMatch := some a.out.size
    phase := .token}
  have bsize : b.out.size = a.out.size + len := by simp [b]
  have valid : ¬ (off = 0 ∨ off > a.out.size ∨ a.out.size + len > c.args.cap) := by omega
  have step : Abstract.step c.input c.args.cap a = b := by simp [Abstract.step, phase, valid, b]
  have answer : Abstract.resume c.input c.args.cap b = c.answer := by
    rw [← h.answer]
    simp only [Abstract.resume, Abstract.walk, phase, step]
    rfl
  have finish := done_segment c t (placed_of_frame c.contract.imageNoWrap
    c.contract.outputImageDisjoint h.image copy.frame) wherePC
  let u := doneWords t
  have segment : Segment c s u (k+3) := segment_trans c s t u k 3 copy finish
  obtain ⟨out2, mem, stable⟩ := done_registers t
  have stable : Stable s u := stable_trans keep stable
  have values (r : Fin 31) (hr : r.val = 0 ∨ r.val = 1 ∨ r.val = 3 ∨ r.val = 4 ∨
      r.val = 5 ∨ r.val = 16 ∨ r.val = 17) : u.x r = s.x r := stable r hr
  have inputSize : c.input.size = c.args.n := by simp [Context.input]
  have t0 : t.x 0 = ptr c.args.src a.pos := (keep 0 (by decide)).trans src
  have t1 : t.x 1 = ptr c.args.src c.args.n := (keep 1 (by decide)).trans srcEnd
  have compare : (t.x 0).toNat < (t.x 1).toNat ↔ a.pos < c.args.n := by
    rw [t0, t1, ptr_toNat c.args.src _ c.contract.srcNoWrap]
    rw [ptr_toNat c.args.src _ (by have hn := c.contract.srcNoWrap; unfold NoWrap at hn; omega)]
    omega
  have output : Lz4W.bytes u.mem c.args.dst b.out.size = b.out := by
    change Lz4W.bytes (doneWords t).mem c.args.dst b.out.size = _
    rw [mem, bsize]
    exact prefix_bytes c.args.dst a.out off len t.mem bytes
  have source : Lz4W.bytes u.mem c.args.src c.args.n = c.input :=
    (source_of_frame c.contract.srcNoWrap c.contract.dataDisjoint segment.frame).trans h.source
  have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint h.image segment.frame
  have frame := frame_trans h.frame segment.frame
  have abi := abi_trans h.abi segment.abi
  have lastBound : ∀ start, b.lastMatch = some start → 0 < start ∧ start ≤ b.out.size := by
    intro start hs
    have he : a.out.size = start := Option.some.inj hs
    rw [← he, bsize]
    omega
  by_cases more : a.pos < c.args.n
  · have pcHead : u.pc = pc c 19 := by
      change (doneWords t).pc = _
      rw [done_pc, ite_eq_left (compare.mpr more), wherePC]
      simp [pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    have next : LoopInv c .token b u := {
      limits := h.limits
      position := h.position
      capacity := by rw [bsize]; exact fits
      lastBound := lastBound
      location := pcHead
      phase := trivial
      guards := more
      scalars := by
        refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
        · exact (values 0 (by decide)).trans src
        · exact (values 1 (by decide)).trans srcEnd
        · exact out2.trans endPtr |>.trans (by rw [bsize])
        · exact (values 3 (by decide)).trans dstEnd
        · exact (values 4 (by decide)).trans dstBase
        · simpa [Cursors, phase, b] using (values 5 (by decide)).trans matchStart
        · exact (values 16 (by decide)).trans srcFast
        · exact (values 17 (by decide)).trans dstFast
      phaseRegs := trivial
      source := source
      historyBytes := output
      image := image
      frame := frame
      abi := abi
      answer := answer }
    refine Or.inl ⟨.token, b, u, k+3, by omega, segment, next,
      .cons a b b step (.refl b), ?_, ?_⟩ <;>
      simp only [credit, cutWeight, bsize, show b.pos = a.pos from rfl] <;> omega
  · have posEnd : a.pos = c.args.n := by omega
    let d : Abstract.State := {b with phase := .refuse}
    have refuse : Abstract.step c.input c.args.cap b = d := by
      simp [Abstract.step, b, d, inputSize, posEnd]
    have refusedAnswer : c.answer = none := by
      rw [← answer]
      simp [Abstract.resume, Abstract.walk, b, Abstract.loop, Abstract.turn, Abstract.head,
        Abstract.step, inputSize, posEnd]
    have pcFail : u.pc = pc c 234 := by
      change (doneWords t).pc = _
      rw [done_pc, ite_eq_right (fun hlt => more (compare.mp hlt)), wherePC]
      simp [pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    have next : LoopInv c (.refused .matchAtEnd) d u := {
      limits := h.limits
      position := h.position
      capacity := by change b.out.size ≤ _; rw [bsize]; exact fits
      lastBound := lastBound
      location := pcFail
      phase := trivial
      guards := trivial
      scalars := trivial
      phaseRegs := trivial
      source := source
      historyBytes := output
      image := image
      frame := frame
      abi := abi
      answer := by rw [refusedAnswer]; rfl }
    refine Or.inl ⟨.refused .matchAtEnd, d, u, k+3, by omega, segment, next,
      .cons a b d step (.cons b d d refuse (.refl d)), ?_, ?_⟩ <;>
      change _ <;> simp only [credit, cutWeight, show d.out.size = a.out.size + len from bsize, show d.pos = a.pos from rfl] <;> omega

end Lz4W.Paths.P
