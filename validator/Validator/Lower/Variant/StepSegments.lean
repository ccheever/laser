import Validator.Lower.Variant.LayerExtra
import Validator.Lower.Variant.StepFetch

namespace Validator.Lower.Variant
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] static layout certificates.
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

def Segment (start : Nat) (xs : List Arm64.Instr) : Prop :=
  ∀ j : Fin xs.length, ∃ k : Fin Image.intended.length,
    k.val = start+j.val ∧ Image.intended[k.val] = xs[j]

instance (start : Nat) (xs : List Arm64.Instr) : Decidable (Segment start xs) := by
  unfold Segment
  infer_instance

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
  change Image.intended[k.val] = (xs++ys)[j.val] at hi
  change Image.intended[k.val] = xs[j.val]
  simpa only [List.getElem_append_left j.isLt] using hi

theorem segment_right (start : Nat) (xs ys : List Arm64.Instr)
    (h : Segment start (xs++ys)) : Segment (start+xs.length) ys := by
  intro j
  obtain ⟨k,hk,hi⟩ := h ⟨xs.length+j.val,by simpa only [List.length_append] using Nat.add_lt_add_left j.isLt xs.length⟩
  refine ⟨k,?_,?_⟩
  · change k.val = start+(xs.length+j.val) at hk
    omega
  · change Image.intended[k.val] = (xs++ys)[xs.length+j.val] at hi
    change Image.intended[k.val] = ys[j.val]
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
  have hc : ExtraPlain (cmp c) = true := rfl
  have hm := (extraPlain_effect (cmp c) hc s).1
  refine ⟨segment_at base start _ hl ⟨0,by simp⟩ s (by simpa using hpc), ?_, ?_⟩
  · rw [hm]; exact outside_refl _ _
  · refine ⟨segment_at base start _ hl ⟨1,by simp⟩ _ ?_, outside_refl _ _, trivial⟩
    rw [cmp_pc, hpc]
    simp [Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

theorem jump_framed (base : Addr) (out : Region) (j : Fin Image.intended.length)
    (off : Addr) (s : Arm64.State) (hi : Image.intended[j.val] = .branch false off)
    (hpc : s.pc = base + BitVec.ofNat 64 (4*j.val)) :
    FramedPath base out [.branch false off] s := by
  exact ⟨⟨j,hpc,hi⟩,outside_refl _ _,trivial⟩

theorem segment_framed (base : Addr) (out : Region) (start : Nat)
    (xs : List Arm64.Instr) (hl : Segment start xs) (hp : xs.all ExtraPlain = true)
    (s : Arm64.State) (hpc : s.pc = base + BitVec.ofNat 64 (4*start)) :
    FramedPath base out xs s := by
  induction xs generalizing start s with
  | nil => trivial
  | cons i xs ih =>
    have hplain : ExtraPlain i = true ∧ xs.all ExtraPlain = true := by simpa using hp
    obtain ⟨k,hk,hi⟩ := hl ⟨0,by simp⟩
    have he := extraPlain_effect i hplain.1 s
    refine ⟨⟨k,?_,hi⟩,?_, ih (start+1) (segment_tail _ _ _ hl) hplain.2 _ ?_⟩
    · simpa [hk] using hpc
    · rw [he.1]; exact outside_refl _ _
    · rw [he.2,hpc]
      simp [Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

end Validator.Lower.Variant
