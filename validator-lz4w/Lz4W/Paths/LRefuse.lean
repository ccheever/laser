import Lz4W.Paths.LPrologue

/-! [inferred] Literal extent failures reach the frozen refused cut before
any literal load or store. Partial output remains the inherited history.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — literal refusal guards.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 800000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem inputGuard_bad_eq (s : State)
    (hlt : (s.x 1-s.x 0).toNat < (s.x 7).toNat) :
    execute [64,65,66] s =
      {s.writeX 12 (s.x 1-s.x 0) with flags := cmpFlags (s.x 7) (s.x 1-s.x 0), pc := s.pc+680} := by
  simp only [execute, Machine.execWords,word_64,word_65,word_66,exec_sub,exec_cmp,Lower.exec_branchCond]
  simp [operandSP,operand,shift,State.read,State.readX,State.writeX,Width.bits,hlt,BitVec.add_assoc]
  simpa only [BitVec.toNat_sub] using hlt

theorem outputGuard_bad_eq (s : State)
    (hlt : (s.x 3-s.x 2).toNat < (s.x 7).toNat) :
    execute [67,68,69] s =
      {s.writeX 13 (s.x 3-s.x 2) with flags := cmpFlags (s.x 7) (s.x 3-s.x 2), pc := s.pc+668} := by
  simp only [execute, Machine.execWords,word_67,word_68,word_69,exec_sub,exec_cmp,Lower.exec_branchCond]
  simp [operandSP,operand,shift,State.read,State.readX,State.writeX,Width.bits,hlt,BitVec.add_assoc]
  simpa only [BitVec.toNat_sub] using hlt

theorem literal_refused_result (c : Context) (a : Abstract.State) (s t : State)
    (why : Refusal) (token len k : Nat) (h : LoopInv c .literalCopy a s)
    (hp : a.phase = .literalCopy token len) (hs : Segment c s t k)
    (hk : 0 < k) (hkb : k ≤ 160) (hpc : t.pc = pc c 234) (hm : t.mem = s.mem)
    (hstep : Abstract.step c.input c.args.cap a = {a with phase := .refuse}) :
    PathResult c .literalCopy a s := by
  let b : Abstract.State := {a with phase := .refuse}
  have hf := frame_trans h.frame hs.frame
  have hi : LoopInv c (.refused why) b t := by
    refine ⟨h.limits,h.position,h.capacity,h.lastBound,hpc,?_,?_,?_,?_,?_,?_,?_,hf,
      abi_trans h.abi hs.abi,?_⟩
    · trivial
    · trivial
    · trivial
    · trivial
    · exact source_of_frame c.contract.srcNoWrap c.contract.dataDisjoint hf
    · simpa only [b,hm] using h.historyBytes
    · exact placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint c.contract.placed hf
    · change Abstract.resume c.input c.args.cap {a with phase := .refuse} = c.answer
      rw [←hstep]
      exact (resume_literal_step c.input c.args.cap a token len hp).trans h.answer
  refine Or.inl ⟨.refused why,b,t,k,hk,hs,hi,.cons a b b hstep (.refl b),?_,?_⟩
  all_goals simp only [credit,cutWeight,b]; omega

theorem literal_guard_refusal (c : Context) (a : Abstract.State) (s : State) (token len : Nat)
    (h : LoopInv c .literalCopy a s) (hp : a.phase = .literalCopy token len)
    (bad : c.args.n < a.pos+len ∨ c.args.cap < a.out.size+len) :
    PathResult c .literalCopy a s := by
  have hregs : tokenLength token len ∧ len ≤ Lz4Spec.maxBytes ∧
      s.x 6 = BitVec.ofNat 64 token ∧ s.x 7 = BitVec.ofNat 64 len := by
    simpa only [PhaseRegs,hp] using h.phaseRegs
  obtain ⟨h0,h1,h2,h3,h4,h5,h16,h17⟩ := h.scalars
  have hn : c.args.n < 2^64 := by have := h.limits.1; unfold Lz4Spec.maxBytes at this; omega
  have hc : c.args.cap < 2^64 := by have := h.limits.2; unfold Lz4Spec.maxBytes at this; omega
  have hl : len < 2^64 := by have := hregs.2.1; unfold Lz4Spec.maxBytes at this; omega
  have hpos : a.pos < 2^64 := by have := h.position; omega
  have ho : a.out.size < 2^64 := by have := h.capacity; omega
  have hri : s.x 1-s.x 0 = BitVec.ofNat 64 (c.args.n-a.pos) := by
    rw [h1,h0]; exact ptr_sub_ptr _ _ _ h.position
  have hro : s.x 3-s.x 2 = BitVec.ofNat 64 (c.args.cap-a.out.size) := by
    rw [h3,h2]; exact ptr_sub_ptr _ _ _ h.capacity
  have hsize : c.input.size = c.args.n := by simp [Context.input]
  have hposition := h.position
  have hcapacity := h.capacity
  have hs0 := follows_segment c [64,65,66] s h.image (inputGuard_follows c s h.location)
  by_cases over : c.args.n < a.pos+len
  · have hlt : (s.x 1-s.x 0).toNat < (s.x 7).toNat := by
      rw [hri,hregs.2.2.2]
      simp only [BitVec.toNat_ofNat]
      omega
    have he := inputGuard_bad_eq s hlt
    apply literal_refused_result c a s (execute [64,65,66] s) .literalInput token len 3 h hp hs0
      (by decide) (by decide)
    · rw [he]
      change s.pc+680 = _
      rw [show s.pc = pc c 64 from h.location]
      simp [pc,ptr,BitVec.add_assoc]
    · rw [he]; rfl
    · simp only [Abstract.step,hp,hsize,over,↓reduceIte]
  · have good : a.pos+len ≤ c.args.n := by omega
    have hle : (s.x 7).toNat ≤ (s.x 1-s.x 0).toNat := by
      rw [hri,hregs.2.2.2]
      simp only [BitVec.toNat_ofNat]
      omega
    let u := execute [64,65,66] s
    have eu := inputGuard_eq s hle
    have upc : u.pc = pc c 67 := by
      change (execute _ s).pc = _
      rw [eu]
      change s.pc+12 = _
      rw [show s.pc = pc c 64 from h.location]
      simp [pc,ptr,BitVec.add_assoc]
    have ui := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint h.image hs0.frame
    have hlt : (u.x 3-u.x 2).toNat < (u.x 7).toNat := by
      change ((execute _ s).x 3-(execute _ s).x 2).toNat < ((execute _ s).x 7).toNat
      rw [eu]
      simp only [State.writeX]
      change (s.x 3-s.x 2).toNat < (s.x 7).toNat
      rw [hro,hregs.2.2.2]
      simp only [BitVec.toNat_ofNat]
      omega
    have he := outputGuard_bad_eq u hlt
    have hs1 := follows_segment c [67,68,69] u ui (outputGuard_follows c u upc)
    have hs := segment_trans c s u _ 3 3 hs0 hs1
    apply literal_refused_result c a s (execute [67,68,69] u) .literalCapacity token len 6 h hp hs
      (by decide) (by decide)
    · rw [he]
      change u.pc+668 = _
      simp [upc,pc,ptr,BitVec.add_assoc]
    · rw [he]
      change u.mem = s.mem
      change (execute _ s).mem = _
      rw [eu]; rfl
    · have hlsize : (c.input.extract a.pos (a.pos+len)).size = len := by
        simp only [ByteArray.size_extract,hsize,Nat.min_eq_left good]; omega
      simp only [Abstract.step,hp,hsize,over,↓reduceIte,hlsize,
        show c.args.cap < a.out.size+len by omega]

end Lz4W.Paths.L
