import Lz4W.Paths.EState
import Lz4W.Paths.EAbstract

/-! [inferred] Token parsing: the load, nibble guard and outgoing scalar cuts.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — E owns words 19–25 and the small-capacity refusal.
-/
namespace Lz4W.Paths.E
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option linter.unusedSimpArgs false

private def loaded (s : State) : State :=
  {(s.writeX 6 ((s.mem (s.x 0)).setWidth 64)).writeX 0 (s.x 0 + 1) true with pc := s.pc+4}

private def shifted (s : State) : State :=
  {(loaded s).writeX 7 (BitVec.ofNat 64 ((s.mem (s.x 0)).toNat / 16)) with pc := (loaded s).pc+4}

private def parsed (s : State) : State :=
  {shifted s with
    flags := (addWithCarry (BitVec.ofNat 32 ((s.mem (s.x 0)).toNat/16)) (~~~(15#32)) true).2
    pc := (shifted s).pc+4}

private theorem token_prefix (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .token a s) : Segment c s (parsed s) 3 := by
  have h0 : s.x 0 = ptr c.args.src a.pos := h.scalars.1
  have hpc : s.pc = pc c 19 := h.location
  have ha : AccessSafe c.args i19 s := by
    apply access_load_source c.args s .b 6 0 (.post 1) a.pos
    · simpa [address, State.readX] using h0
    · exact c.contract.srcNoWrap
    · have := h.guards
      change a.pos < c.args.n at this
      change a.pos+1 ≤ c.args.n
      omega
  apply Trace.segment (image := h.image)
  refine .cons s (loaded s) _ 2 19 i19 word19 hpc ha (exec_i19 s) ?_
  refine .cons (loaded s) (shifted s) _ 1 20 i20 word20 ?_ (access_none rfl) ?_ ?_
  · simp [loaded, State.writeX, show (6 : Fin 31).val = 6 from rfl, show (7 : Fin 31).val = 7 from rfl, hpc, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  · exact exec_i20 (loaded s) (s.mem (s.x 0)) (by simp [loaded, State.writeX, show (6 : Fin 31).val = 6 from rfl, show (7 : Fin 31).val = 7 from rfl])
  refine .cons (shifted s) (parsed s) _ 0 21 i21 word21 ?_ (access_none rfl) ?_ (.nil _)
  · simp [shifted, loaded, State.writeX, hpc, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  · unfold i21
    rw [exec_cmp]
    simp [parsed, shifted, loaded, State.read, State.readX, State.writeX, Width.bits, operand,
      show (7 : Fin 31).val = 7 from rfl, BitVec.setWidth_ofNat_of_le]

private theorem parsed_pc (c : Context) (s : State) (h : s.pc = pc c 19) :
    (parsed s).pc = pc c 22 := by
  simp [parsed, i21, exec_cmp, shifted, loaded, State.writeX, h, pc, ptr,
    BitVec.add_assoc, ← BitVec.ofNat_add]

private theorem parsed_mem (s : State) : (parsed s).mem = s.mem := by
  simp [parsed, i21, exec_cmp, shifted, loaded, State.writeX, show (6 : Fin 31).val = 6 from rfl, show (7 : Fin 31).val = 7 from rfl]

private theorem parsed_token (s : State) :
    (parsed s).x 6 = BitVec.ofNat 64 (s.mem (s.x 0)).toNat := by
  simp [parsed, i21, exec_cmp, shifted, loaded, State.writeX, show (6 : Fin 31).val = 6 from rfl, show (7 : Fin 31).val = 7 from rfl, BitVec.ofNat_toNat]

private theorem parsed_nibble (s : State) :
    (parsed s).x 7 = BitVec.ofNat 64 ((s.mem (s.x 0)).toNat/16) := by
  simp [parsed, i21, exec_cmp, shifted, loaded, State.writeX, show (6 : Fin 31).val = 6 from rfl, show (7 : Fin 31).val = 7 from rfl]

private theorem nibble_cmp : ∀ b : BitVec 8,
    condition (addWithCarry (BitVec.ofNat 32 (b.toNat/16)) (~~~(15#32)) true).2 0 =
      decide (b.toNat/16 = 15) := by decide

private theorem parsed_eq (s : State) :
    condition (parsed s).flags 0 = decide ((s.mem (s.x 0)).toNat/16 = 15) :=
  nibble_cmp (s.mem (s.x 0))

private def afterToken (a : Abstract.State) (token : Nat) : Abstract.State :=
  {a with pos := a.pos+1, phase := .literalLength token}

private theorem token_phase {c : Context} {a : Abstract.State} {s : State}
    (h : LoopInv c .token a s) : a.phase = .token := by
  have hp := h.phase
  cases he : a.phase <;> simp_all [PhaseAt]

private theorem token_step (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .token a s) :
    Abstract.step c.input c.args.cap a = afterToken a (s.mem (s.x 0)).toNat := by
  have hp : a.pos < c.args.n := h.guards
  have hi : c.input.size = c.args.n := by simp [Context.input]
  have hin : a.pos < c.input.size := by omega
  have hb : c.input[a.pos].toNat = (s.mem (s.x 0)).toNat := by
    have he := congrArg (fun bytes : ByteArray => bytes[a.pos]!.toNat) h.source
    rw [getElem!_pos (bytes s.mem c.args.src c.args.n) a.pos (by simpa using hp),
      getElem!_pos c.input a.pos hin] at he
    rw [bytes_get_nat s.mem c.args.src c.args.n a.pos hp] at he
    simpa only [h.scalars.1] using he.symm
  simp only [Abstract.step, token_phase h, hin, ↓reduceDIte, hb, afterToken]

private theorem parsed_cursors (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .token a s) :
    Cursors c .literalLength (afterToken a (s.mem (s.x 0)).toNat) (parsed s) := by
  have hc := h.scalars
  simp only [Cursors, token_phase h] at hc
  obtain ⟨h0,h1,h2,h3,h4,h5,h16,h17⟩ := hc
  simp [Cursors, afterToken, parsed, shifted, loaded, State.writeX,
    h0,h1,h2,h3,h4,h5,h16,h17, ptr, BitVec.ofNat_add, BitVec.add_assoc]

private theorem token_long (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .token a s) (long : (s.mem (s.x 0)).toNat/16 = 15) :
    PathResult c .token a s := by
  let b := afterToken a (s.mem (s.x 0)).toNat
  let t := {parsed s with pc := pc c 52}
  have hpc := parsed_pc c s h.location
  have he : exec i22 (parsed s) = t := by
    simp only [i22, exec]
    rw [parsed_eq s, long]
    simp [hpc, t, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  have one : Segment c (parsed s) t 1 := by
    have image : Placed c.base (parsed s).mem := by rw [parsed_mem]; exact h.image
    simpa only [he] using segment_step_at c (parsed s) image 22 i22 word22 hpc (access_none rfl)
  have seg : Segment c s t 4 := segment_trans c s (parsed s) t 3 1 (token_prefix c a s h) one
  have step := token_step c a s h
  have inv : LoopInv c .literalLength b t := by
    apply scalar_inv c .token .literalLength a b s t h 4 seg
    · have hp : a.pos < c.args.n := h.guards
      dsimp [b, afterToken]; omega
    · rfl
    · rfl
    · exact parsed_mem s
    · rfl
    · trivial
    · trivial
    · exact parsed_cursors c a s h
    · change (s.mem (s.x 0)).toNat < 256 ∧ _
      refine ⟨(s.mem (s.x 0)).isLt, long, ?_, ?_⟩
      · exact parsed_token s
      · change (parsed s).x 7 = 15
        rw [parsed_nibble, long]; rfl
    · rw [show b = Abstract.step c.input c.args.cap a from step.symm]
      exact resume_token_step c.input c.args.cap a (token_phase h)
  apply Or.inl
  refine ⟨.literalLength, b, t, 4, by decide, seg, inv, ?_, ?_, ?_⟩
  · exact .cons a b b step (.refl b)
  · have hp : a.pos < c.args.n := h.guards
    simp only [credit, cutWeight, b, afterToken]
    omega
  · have hp : a.pos < c.args.n := h.guards
    simp only [credit, cutWeight, b, afterToken]
    omega

private def guard23 (c : Context) (s : State) : State := {parsed s with pc := pc c 23}
private def guard24 (c : Context) (s : State) : State :=
  {guard23 c s with
    flags := (addWithCarry ((parsed s).x 0) (~~~(parsed s).x 16) true).2
    pc := pc c 24}
private def guard25 (c : Context) (s : State) : State :=
  {guard24 c s with
    flags := (if condition (guard24 c s).flags 9 then
      (addWithCarry ((parsed s).x 2) (~~~(parsed s).x 17) true).2 else flagsOfBits 2)
    pc := pc c 25}
private def guarded (c : Context) (s : State) : State :=
  {guard25 c s with pc := if condition (guard25 c s).flags 2 then pc c 64 else pc c 26}

private theorem guard_segment (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .token a s) (short : (s.mem (s.x 0)).toNat/16 ≠ 15) :
    Segment c s (guarded c s) 7 := by
  have hpc := parsed_pc c s h.location
  have image : Placed c.base (parsed s).mem := by rw [parsed_mem]; exact h.image
  have rest : Trace c (parsed s) (guarded c s) 4 := by
    refine .cons (parsed s) (guard23 c s) _ 3 22 i22 word22 hpc (access_none rfl) ?_ ?_
    · simp only [i22, exec]
      rw [parsed_eq s]
      simp [short, guard23, hpc, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    refine .cons (guard23 c s) (guard24 c s) _ 2 23 i23 word23 rfl (access_none rfl) ?_ ?_
    · unfold i23
      rw [exec_cmp]
      simp [guard24, guard23, State.read, State.readX, operand, shift, BitVec.shiftLeft_zero, Width.bits,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
      exact congrArg (fun z => (addWithCarry ((parsed s).x 0) (~~~z) true).2)
        (BitVec.shiftLeft_zero ((parsed s).x 16))
    refine .cons (guard24 c s) (guard25 c s) _ 1 24 i24 word24 rfl (access_none rfl) ?_ ?_
    · unfold i24
      rw [exec_ccmp]
      simp [guard25, guard24, guard23, State.read, State.readX, operand, shift, BitVec.shiftLeft_zero, Width.bits,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
      exact congrArg (fun z => if condition (guard24 c s).flags 9 then
        (addWithCarry ((parsed s).x 2) (~~~z) true).2 else flagsOfBits 2)
        (BitVec.shiftLeft_zero ((parsed s).x 17))
    refine .cons (guard25 c s) (guarded c s) _ 0 25 i25 word25 rfl (access_none rfl) ?_ (.nil _)
    simp only [i25, exec, guarded, show (guard25 c s).pc = pc c 25 from rfl]
    split <;> simp [pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  exact segment_trans c s (parsed s) (guarded c s) 3 4 (token_prefix c a s h) (rest.segment image)

private theorem guard_source (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .token a s) : condition (guard24 c s).flags 9 =
      decide (a.pos+18 ≤ c.args.n) := by
  have hc := parsed_cursors c a s h
  obtain ⟨h0,h1,h2,h3,h4,h5,h16,h17⟩ := hc
  change condition (addWithCarry ((parsed s).x 0) (~~~(parsed s).x 16) true).2 9 = _
  dsimp only [afterToken] at h0
  rw [cmp64_ls, h0, h16]
  apply Bool.eq_iff_iff.mpr
  simp only [decide_eq_true_eq]
  have hn := c.contract.srcNoWrap
  unfold NoWrap at hn
  have hp : a.pos < c.args.n := h.guards
  rw [ptr_toNat _ _ (by omega), ptr_toNat _ _ (by omega)]
  omega

private theorem guard_dest (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .token a s) :
    condition (addWithCarry ((parsed s).x 2) (~~~(parsed s).x 17) true).2 2 =
      decide (c.args.cap ≤ a.out.size+32) := by
  have hc := parsed_cursors c a s h
  obtain ⟨h0,h1,h2,h3,h4,h5,h16,h17⟩ := hc
  rw [cmp64_hs, h2, h17]
  have hn := c.contract.dstNoWrap
  unfold NoWrap at hn
  have hp := h.capacity
  rw [ptr_toNat _ _ (by omega), ptr_toNat _ _ (by dsimp [afterToken]; omega)]
  apply Bool.eq_iff_iff.mpr
  simp only [decide_eq_true_eq]
  dsimp [afterToken]
  omega

private theorem guard_fail (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .token a s) : condition (guard25 c s).flags 2 =
      decide (¬(a.pos+18 ≤ c.args.n ∧ a.out.size+33 ≤ c.args.cap)) := by
  change condition (if condition (guard24 c s).flags 9 then _ else _) 2 = _
  rw [guard_source c a s h]
  by_cases hs : a.pos+18 ≤ c.args.n
  · simp only [hs, decide_true, ↓reduceIte]
    rw [guard_dest c a s h]
    apply Bool.eq_iff_iff.mpr
    simp only [decide_eq_true_eq]
    simp only [true_and]
    omega
  · simp [hs, flagsOfBits, condition]

private def literalParsed (a : Abstract.State) (token : Nat) : Abstract.State :=
  {a with pos := a.pos+1, phase := .literalCopy token (token/16)}

private theorem literal_step (c : Context) (a : Abstract.State) (s : State)
    (short : (s.mem (s.x 0)).toNat/16 ≠ 15)
    (cap : (s.mem (s.x 0)).toNat/16 ≤ c.args.cap) :
    Abstract.step c.input c.args.cap (afterToken a (s.mem (s.x 0)).toNat) =
      literalParsed a (s.mem (s.x 0)).toNat := by
  simp [Abstract.step, afterToken, literalParsed, Lz4Spec.readLength, short, Nat.not_lt.mpr cap]

private theorem literal_answer (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .token a s) (short : (s.mem (s.x 0)).toNat/16 ≠ 15)
    (cap : (s.mem (s.x 0)).toNat/16 ≤ c.args.cap) :
    Abstract.resume c.input c.args.cap (literalParsed a (s.mem (s.x 0)).toNat) =
      Abstract.resume c.input c.args.cap a := by
  rw [← literal_step c a s short cap, resume_step_non_token _ _ _ (by simp [afterToken])]
  rw [← token_step c a s h]
  exact resume_token_step c.input c.args.cap a (token_phase h)

private theorem literal_cursors (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .token a s) (cut : Cut) (hcut : cut = .shortcut ∨ cut = .literalCopy) :
    Cursors c cut (literalParsed a (s.mem (s.x 0)).toNat) (guarded c s) := by
  have hc := parsed_cursors c a s h
  rcases hcut with rfl | rfl
  all_goals simpa only [Cursors, literalParsed, afterToken, guarded, guard25, guard24, guard23] using hc

private theorem literal_regs (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .token a s) (short : (s.mem (s.x 0)).toNat/16 ≠ 15) :
    PhaseRegs c (literalParsed a (s.mem (s.x 0)).toNat) (guarded c s) := by
  have hb := (s.mem (s.x 0)).isLt
  have hn : (s.mem (s.x 0)).toNat/16 < 15 := by omega
  refine ⟨⟨hb, Nat.min_eq_right (by omega)⟩, ?_, ?_, ?_⟩
  · have hl := h.limits.2
    unfold Lz4Spec.maxBytes
    omega
  · exact parsed_token s
  · exact parsed_nibble s

private theorem token_short (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .token a s) (short : (s.mem (s.x 0)).toNat/16 ≠ 15)
    (cap : (s.mem (s.x 0)).toNat/16 ≤ c.args.cap) : PathResult c .token a s := by
  let b := literalParsed a (s.mem (s.x 0)).toNat
  let t := guarded c s
  have seg := guard_segment c a s h short
  have ha := token_step c a s h
  have hb := literal_step c a s short cap
  have steps : Abstract.Steps c.input c.args.cap a b :=
    .cons a _ _ ha (.cons _ b b hb (.refl b))
  have pos : b.pos ≤ c.args.n := by
    have hp : a.pos < c.args.n := h.guards
    dsimp [b, literalParsed]; omega
  have mem : t.mem = s.mem := parsed_mem s
  have ans := literal_answer c a s h short cap
  by_cases margins : a.pos+18 ≤ c.args.n ∧ a.out.size+33 ≤ c.args.cap
  · have loc : AtCut c .shortcut t := by
      change (if condition (guard25 c s).flags 2 then _ else _) = _
      rw [guard_fail c a s h]
      simp [margins]
    have inv : LoopInv c .shortcut b t := by
      apply scalar_inv c .token .shortcut a b s t h 7 seg pos rfl rfl mem loc
        (by trivial) ?_ (literal_cursors c a s h _ (Or.inl rfl))
        (literal_regs c a s h short) ans
      refine ⟨(s.mem (s.x 0)).toNat, (s.mem (s.x 0)).toNat/16, rfl, ?_, ?_, margins.2⟩
      · have hi := (s.mem (s.x 0)).isLt; omega
      · exact margins.1
    apply Or.inl
    refine ⟨.shortcut,b,t,7,by decide,seg,inv,steps,?_,?_⟩
    all_goals
      have hp : a.pos < c.args.n := h.guards
      simp only [credit,cutWeight,b,literalParsed]
      omega
  · have loc : AtCut c .literalCopy t := by
      change (if condition (guard25 c s).flags 2 then _ else _) = _
      rw [guard_fail c a s h]
      simp [margins]
    have inv := scalar_inv c .token .literalCopy a b s t h 7 seg pos rfl rfl mem loc
      (by trivial) (by trivial) (literal_cursors c a s h _ (Or.inr rfl))
      (literal_regs c a s h short) ans
    apply Or.inl
    refine ⟨.literalCopy,b,t,7,by decide,seg,inv,steps,?_,?_⟩
    all_goals
      have hp : a.pos < c.args.n := h.guards
      simp only [credit,cutWeight,b,literalParsed]
      omega

private theorem small_cap_refusal (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .token a s) (short : (s.mem (s.x 0)).toNat/16 ≠ 15)
    (over : c.args.cap < (s.mem (s.x 0)).toNat/16) :
    ∃ t k, 0 < k ∧ k ≤ 13 ∧ Segment c s t k ∧ t.pc = pc c 234 ∧ t.mem = s.mem := by
  let len := (s.mem (s.x 0)).toNat/16
  let v := guarded c s
  have hp : a.pos < c.args.n := h.guards
  have hbyte := (s.mem (s.x 0)).isLt
  have hlen : len < 15 := by dsimp [len]; omega
  have hcap : c.args.cap ≤ 13 := by omega
  have hpc : v.pc = pc c 64 := by
    change (if condition (guard25 c s).flags 2 then _ else _) = _
    rw [guard_fail c a s h]
    have hm : ¬(a.pos+18 ≤ c.args.n ∧ a.out.size+33 ≤ c.args.cap) := by omega
    simp [hm]
  have hc := parsed_cursors c a s h
  obtain ⟨h0,h1,h2,h3,h4,h5,h16,h17⟩ := hc
  dsimp only [afterToken] at h0 h2
  have hv0 : v.x 0 = ptr c.args.src (a.pos+1) := h0
  have hv1 : v.x 1 = ptr c.args.src c.args.n := h1
  have hv2 : v.x 2 = ptr c.args.dst a.out.size := h2
  have hv3 : v.x 3 = ptr c.args.dst c.args.cap := h3
  have hv7 : v.x 7 = BitVec.ofNat 64 len := parsed_nibble s
  have hmem : v.mem = s.mem := parsed_mem s
  have himage : Placed c.base v.mem := by rw [hmem]; exact h.image
  let u := exec i64 v
  let w := exec i65 u
  let z := exec i66 w
  have hu : u.pc = pc c 65 := by
    simp [u, i64, hpc, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  have hw : w.pc = pc c 66 := by
    simp [w, i65, hu, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  have hu12 : u.x 12 = BitVec.ofNat 64 (c.args.n-(a.pos+1)) := by
    dsimp [u]
    unfold i64
    rw [exec_sub, operand_shift0]
    simp [State.read, Width.bits, State.readX, State.write, State.writeX, hv0, hv1]
    exact ptr_sub c.args.src (a.pos+1) c.args.n (by omega)
      (by have := h.limits.1; unfold Lz4Spec.maxBytes at this; omega)
  have hu7 : u.x 7 = BitVec.ofNat 64 len := by
    dsimp [u]; unfold i64; rw [exec_sub]
    simp [State.write, State.writeX, Width.bits, hv7]
  have htest : condition w.flags 8 = decide (c.args.n-(a.pos+1) < len) := by
    dsimp [w]; unfold i65; rw [exec_cmp, operand_shift0]
    change condition (addWithCarry (u.x 7) (~~~u.x 12) true).2 8 = _
    rw [cmp64_hi, hu7, hu12]
    apply Bool.eq_iff_iff.mpr
    simp only [decide_eq_true_eq, BitVec.toNat_ofNat]
    have hn := h.limits.1
    unfold Lz4Spec.maxBytes at hn
    omega
  have first : Segment c v z 3 := by
    apply Trace.segment (image := himage)
    exact .cons v u z 2 64 i64 word64 hpc (access_none rfl) rfl
      (.cons u w z 1 65 i65 word65 hu (access_none rfl) rfl
      (.cons w z z 0 66 i66 word66 hw (access_none rfl) rfl (.nil z)))
  have zm : z.mem = s.mem := by
    change (exec i66 w).mem = _
    rw [exec_mem_eq i66 w rfl, exec_mem_eq i65 u rfl, exec_mem_eq i64 v rfl, hmem]
  have preSeg := segment_trans c s v z 7 3 (guard_segment c a s h short) first
  by_cases badInput : c.args.n-(a.pos+1) < len
  · refine ⟨z,10,by decide,by decide,preSeg,?_,zm⟩
    change (exec i66 w).pc = _
    simp only [i66, exec]
    rw [htest]
    simp [badInput, hw, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  · have hz : z.pc = pc c 67 := by
      change (exec i66 w).pc = _
      simp only [i66, exec]
      rw [htest]
      simp [badInput, hw, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    let p := exec i67 z
    let q := exec i68 p
    let t := exec i69 q
    have hppc : p.pc = pc c 68 := by
      simp [p, i67, hz, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    have hqpc : q.pc = pc c 69 := by
      simp [q, i68, hppc, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    have hz2 : z.x 2 = v.x 2 := by
      change w.x 2 = _
      dsimp [w]; unfold i65; rw [exec_cmp]
      change u.x 2 = _
      dsimp [u]; unfold i64; rw [exec_sub]
      simp [State.write, State.writeX, Width.bits]
    have hz3 : z.x 3 = v.x 3 := by
      change w.x 3 = _
      dsimp [w]; unfold i65; rw [exec_cmp]
      change u.x 3 = _
      dsimp [u]; unfold i64; rw [exec_sub]
      simp [State.write, State.writeX, Width.bits]
    have hz7 : z.x 7 = BitVec.ofNat 64 len := by
      change (exec i66 w).x 7 = _
      change w.x 7 = _
      change (exec i65 u).x 7 = _
      unfold i65; rw [exec_cmp]
      exact hu7
    have hp13 : p.x 13 = BitVec.ofNat 64 (c.args.cap-a.out.size) := by
      dsimp [p]; unfold i67; rw [exec_sub, operand_shift0]
      simp [State.read, Width.bits, State.readX, State.write, State.writeX, hz2, hz3, hv2, hv3]
      exact ptr_sub c.args.dst a.out.size c.args.cap h.capacity
        (by have := h.limits.2; unfold Lz4Spec.maxBytes at this; omega)
    have hp7 : p.x 7 = BitVec.ofNat 64 len := by
      dsimp [p]; unfold i67; rw [exec_sub]
      simpa [State.write,State.writeX,Width.bits] using hz7
    have htest2 : condition q.flags 8 = true := by
      dsimp [q]; unfold i68; rw [exec_cmp, operand_shift0]
      change condition (addWithCarry (p.x 7) (~~~p.x 13) true).2 8 = _
      rw [cmp64_hi, hp7, hp13]
      apply decide_eq_true
      simp only [BitVec.toNat_ofNat]
      omega
    have tail : Segment c z t 3 := by
      have image : Placed c.base z.mem := by rw [zm]; exact h.image
      apply Trace.segment (image := image)
      exact .cons z p t 2 67 i67 word67 hz (access_none rfl) rfl
        (.cons p q t 1 68 i68 word68 hppc (access_none rfl) rfl
        (.cons q t t 0 69 i69 word69 hqpc (access_none rfl) rfl (.nil t)))
    refine ⟨t,13,by decide,by decide,segment_trans c s z t 10 3 preSeg tail,?_,?_⟩
    · change (exec i69 q).pc = _
      simp only [i69,exec]
      rw [htest2]
      simp [hqpc,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]
    · change (exec i69 q).mem = _
      rw [exec_mem_eq i69 q rfl,exec_mem_eq i68 p rfl,exec_mem_eq i67 z rfl,zm]

private theorem token_over (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .token a s) (short : (s.mem (s.x 0)).toNat/16 ≠ 15)
    (over : c.args.cap < (s.mem (s.x 0)).toNat/16) : PathResult c .token a s := by
  obtain ⟨t,k,hkpos,hk,seg,loc,mem⟩ := small_cap_refusal c a s h short over
  let b : Abstract.State := {a with pos := a.pos+1, phase := .refuse}
  have ha := token_step c a s h
  have hb : Abstract.step c.input c.args.cap (afterToken a (s.mem (s.x 0)).toNat) = b := by
    simp [Abstract.step, afterToken, b, Lz4Spec.readLength, over]
  have ans : Abstract.resume c.input c.args.cap b = Abstract.resume c.input c.args.cap a := by
    rw [← hb, resume_step_non_token _ _ _ (by simp [afterToken]), ← ha]
    exact resume_token_step c.input c.args.cap a (token_phase h)
  have inv : LoopInv c (.refused .literalCapacity) b t := by
    apply scalar_inv c .token _ a b s t h k seg
    · have hp : a.pos < c.args.n := h.guards
      dsimp [b]; omega
    · rfl
    · rfl
    · exact mem
    · exact loc
    · trivial
    · trivial
    · trivial
    · trivial
    · exact ans
  apply Or.inl
  refine ⟨.refused .literalCapacity,b,t,k,?_,seg,inv,?_,?_,?_⟩
  · exact hkpos
  · exact .cons a _ _ ha (.cons _ b b hb (.refl b))
  · have hp : a.pos < c.args.n := h.guards
    simp only [credit,cutWeight,b]
    omega
  · have hp : a.pos < c.args.n := h.guards
    simp only [credit,cutWeight,b]
    omega

private theorem route_token_iff (c : Context) (cut : Cut) (a : Abstract.State) (s : State) :
    route c cut a s = .token ↔ cut = .token := by
  cases cut <;> simp [route]
  all_goals cases he : a.phase <;> simp
  all_goals rename_i off len
  all_goals
    by_cases hp : s.pc = pc c 152 <;>
      by_cases h16 : a.out.size+len+16 ≤ c.args.cap <;>
        by_cases h32 : a.out.size+len+32 ≤ c.args.cap <;>
          by_cases ho : 16 ≤ off <;>
            by_cases hin : a.pos+len+32 ≤ c.args.n <;> simp [hp,h16,h32,ho,hin]

/-- [observed] The exact frozen token slice, including cap ≤13 refusal through words 64–69. -/
theorem tokenParse : TokenParse := by
  intro c cut a s h hr
  have hc := (route_token_iff c cut a s).mp hr
  subst cut
  by_cases long : (s.mem (s.x 0)).toNat/16 = 15
  · exact token_long c a s h long
  · by_cases cap : (s.mem (s.x 0)).toNat/16 ≤ c.args.cap
    · exact token_short c a s h long cap
    · exact token_over c a s h long (by omega)

#print axioms tokenParse
#print axioms token_prefix
end Lz4W.Paths.E
