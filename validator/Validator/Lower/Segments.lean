import Validator.Lower.Fetch

namespace Validator.Lower
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] static layout certificates.
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

def Segment (start : Nat) (xs : List Arm64.Instr) : Prop :=
  ∀ j : Fin xs.length, ∃ k : Fin IdentImage.words.length,
    k.val = start+j.val ∧ IdentImage.intended[k.val]'(by have := k.isLt; simpa [IdentImage.words, IdentImage.intended] using this) = xs[j]

instance (start : Nat) (xs : List Arm64.Instr) : Decidable (Segment start xs) := by
  unfold Segment
  infer_instance

def Plain (i : Arm64.Instr) : Bool := match i with
  | .addSub .. | .logical .. | .moveWide .. | .bitfield .. | .bit .. |
    .vecMovi .. | .vecCompare .. | .vecLogical .. | .vecShrn .. | .vecToGP .. |
    .vecTbl .. | .vecDup .. | .vecShift .. | .vecExt .. => true
  | .memory true _ _ _ (.offset _) => true
  | _ => false

@[simp] theorem writeX_mem (s : Arm64.State) (r : Arm64.Reg) (v : Addr) (sp : Bool) :
    (s.writeX r v sp).mem = s.mem := by
  unfold Arm64.State.writeX
  split <;> simp_all
  split <;> rfl
@[simp] theorem writeV_mem (s : Arm64.State) (r : Arm64.Reg) (v : BitVec 128) :
    (s.writeV r v).mem = s.mem := rfl
@[simp] theorem write_mem (s : Arm64.State) (w : Arm64.Width) (r : Arm64.Reg) (v : BitVec w.bits) (sp : Bool) :
    (s.write w r v sp).mem = s.mem := writeX_mem _ _ _ _
@[simp] theorem mem_ite (p : Prop) [Decidable p] (s t : Arm64.State) :
    (if p then s else t).mem = if p then s.mem else t.mem := by split <;> rfl

theorem plain_effect (i : Arm64.Instr) (hi : Plain i = true) (s : Arm64.State) :
    (Arm64.exec i s).mem = s.mem ∧ (Arm64.exec i s).pc = s.pc+4 := by
  cases i with
  | memory load size d a mode =>
    cases load <;> cases mode <;> simp_all [Plain, Arm64.execMemory, Arm64.address, Arm64.writeback]
  | _ =>
    simp only [Plain] at hi
    all_goals try contradiction
    all_goals simp [Arm64.execAdd, Arm64.execLogical, Arm64.execMoveWide,
      Arm64.execBitfield, Arm64.execBit, Arm64.execVecMovi, Arm64.execVecCompare,
      Arm64.execVecLogical, Arm64.execVecShrn, Arm64.execVecDup, Arm64.execVecTbl,
      Arm64.execVecShift]

theorem plainList_effect (xs : List Arm64.Instr) (h : xs.all Plain = true) (s : Arm64.State) :
    (execList xs s).mem = s.mem ∧
      (execList xs s).pc = s.pc + BitVec.ofNat 64 (4*xs.length) := by
  induction xs generalizing s with
  | nil => simp
  | cons i xs ih =>
    have hs : Plain i = true ∧ xs.all Plain = true := by simpa using h
    have he := plain_effect i hs.1 s
    obtain ⟨hm,hpc⟩ := ih hs.2 (Arm64.exec i s)
    refine ⟨hm.trans he.1, ?_⟩
    simp only [execList_cons, hpc, he.2, List.length_cons]
    have hn : 4*(xs.length+1) = 4+4*xs.length := by omega
    rw [hn]
    change s.pc + BitVec.ofNat 64 4 + BitVec.ofNat 64 (4*xs.length) = _
    simp only [BitVec.ofNat_add, BitVec.add_assoc]

theorem segment_tail (start : Nat) (i : Arm64.Instr) (xs : List Arm64.Instr)
    (h : Segment start (i::xs)) : Segment (start+1) xs := by
  intro j
  obtain ⟨k,hk,hi⟩ := h ⟨j.val+1,by simpa using Nat.succ_lt_succ j.isLt⟩
  refine ⟨k,?_,hi⟩
  change k.val = start+(j.val+1) at hk
  omega

theorem segment_left (start : Nat) (xs ys : List Arm64.Instr)
    (h : Segment start (xs++ys)) : Segment start xs := by
  intro j
  obtain ⟨k,hk,hi⟩ := h ⟨j.val,by simp; omega⟩
  refine ⟨k,hk,?_⟩
  change IdentImage.intended[k.val] = (xs++ys)[j.val] at hi
  change IdentImage.intended[k.val] = xs[j.val]
  simpa only [List.getElem_append_left j.isLt] using hi

theorem segment_right (start : Nat) (xs ys : List Arm64.Instr)
    (h : Segment start (xs++ys)) : Segment (start+xs.length) ys := by
  intro j
  obtain ⟨k,hk,hi⟩ := h ⟨xs.length+j.val,by simpa only [List.length_append] using Nat.add_lt_add_left j.isLt xs.length⟩
  refine ⟨k,?_,?_⟩
  · change k.val = start+(xs.length+j.val) at hk
    omega
  · change IdentImage.intended[k.val] = (xs++ys)[xs.length+j.val] at hi
    change IdentImage.intended[k.val] = ys[j.val]
    simpa only [List.getElem_append_right (show xs.length ≤ xs.length+j.val by omega), Nat.add_sub_cancel_left] using hi

theorem segment_at (base : Addr) (start : Nat) (xs : List Arm64.Instr)
    (hl : Segment start xs) (j : Fin xs.length) (s : Arm64.State)
    (hpc : s.pc = base + BitVec.ofNat 64 (4*(start+j.val))) : At base xs[j] s := by
  obtain ⟨k,hk,hi⟩ := hl j
  exact ⟨k,by simpa [hk] using hpc,hi⟩

theorem head_framed (base : Addr) (out : Region) (start : Nat)
    (c : Showcase.Cond) (off : Addr) (s : Arm64.State)
    (hl : Segment start [cmp c, .branchCond (condCode c.op ^^^ 1#4) off])
    (hpc : s.pc = base + BitVec.ofNat 64 (4*start)) :
    FramedPath base out [cmp c, .branchCond (condCode c.op ^^^ 1#4) off] s := by
  have hc : Plain (cmp c) = true := rfl
  have hm := (plain_effect (cmp c) hc s).1
  refine ⟨segment_at base start _ hl ⟨0,by simp⟩ s (by simpa using hpc), ?_, ?_⟩
  · rw [hm]; exact outside_refl _ _
  · refine ⟨segment_at base start _ hl ⟨1,by simp⟩ _ ?_, outside_refl _ _, trivial⟩
    rw [cmp_pc, hpc]
    simp [Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

theorem jump_framed (base : Addr) (out : Region) (j : Fin IdentImage.words.length)
    (off : Addr) (s : Arm64.State) (hi : IdentImage.intended[j.val]'(by have := j.isLt; simpa [IdentImage.words, IdentImage.intended] using this) = .branch false off)
    (hpc : s.pc = base + BitVec.ofNat 64 (4*j.val)) :
    FramedPath base out [.branch false off] s := by
  exact ⟨⟨j,hpc,hi⟩,outside_refl _ _,trivial⟩

theorem segment_framed (base : Addr) (out : Region) (start : Nat)
    (xs : List Arm64.Instr) (hl : Segment start xs) (hp : xs.all Plain = true)
    (s : Arm64.State) (hpc : s.pc = base + BitVec.ofNat 64 (4*start)) :
    FramedPath base out xs s := by
  induction xs generalizing start s with
  | nil => trivial
  | cons i xs ih =>
    have hplain : Plain i = true ∧ xs.all Plain = true := by simpa using hp
    obtain ⟨k,hk,hi⟩ := hl ⟨0,by simp⟩
    have he := plain_effect i hplain.1 s
    refine ⟨⟨k,?_,hi⟩,?_, ih (start+1) (segment_tail _ _ _ hl) hplain.2 _ ?_⟩
    · simpa [hk] using hpc
    · rw [he.1]; exact outside_refl _ _
    · rw [he.2,hpc]
      simp [Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

end Validator.Lower
