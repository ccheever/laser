import Lz4W.Paths.EExit
import Lz4W.Paths.EAbstract

/-! [inferred] Entry size guards, before LoopInv.limits can be established.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — oversized input/capacity take five/seven actual instructions.
-/
namespace Lz4W.Paths.E
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option linter.unusedSimpArgs false

def entry1 (c : Context) : State := {c.entry.writeX 12 0x40000000 with pc := pc c 1}
def entry2 (c : Context) : State :=
  {entry1 c with
    flags := (addWithCarry (BitVec.ofNat 64 c.args.n) (~~~(0x40000000#64)) true).2
    pc := pc c 2}
def entry3 (c : Context) : State := {entry2 c with pc := pc c 3}
def entry4 (c : Context) : State :=
  {entry3 c with
    flags := (addWithCarry (BitVec.ofNat 64 c.args.cap) (~~~(0x40000000#64)) true).2
    pc := pc c 4}
def entry5 (c : Context) : State := {entry4 c with pc := pc c 5}
def entry6 (c : Context) : State := {entry5 c with pc := pc c 6}
def entry7 (c : Context) : State := {entry6 c with pc := pc c 7}

theorem entry_first (c : Context) : Trace c c.entry (entry2 c) 2 := by
  refine .cons c.entry (entry1 c) _ 1 0 i0 word0 ?_ (access_none rfl) ?_ ?_
  · simpa [pc,ptr] using c.contract.pc
  · simp [i0,execMoveWide,State.write,Width.bits,entry1,c.contract.pc,pc,ptr]
  refine .cons (entry1 c) (entry2 c) _ 0 1 i1 word1 rfl (access_none rfl) ?_ (.nil _)
  unfold i1
  rw [exec_cmp,operand_shift0]
  simp [entry2,entry1,State.read,State.readX,State.writeX,Width.bits,c.contract.length,
    pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]

theorem entry_n_test (c : Context) : condition (entry2 c).flags 8 =
    decide (Lz4Spec.maxBytes < c.args.n) := by
  change condition (addWithCarry (BitVec.ofNat 64 c.args.n) (~~~(0x40000000#64)) true).2 8 = _
  rw [Machine.condition_hi]
  change decide (1073741824 < (BitVec.ofNat 64 c.args.n).toNat) = _
  rw [(entry_sizes_faithful c.contract).1]
  rfl

theorem entry_pass_n (c : Context) (hn : c.args.n ≤ Lz4Spec.maxBytes) :
    Segment c c.entry (entry3 c) 3 := by
  have first := entry_first c
  have tail : Trace c (entry2 c) (entry3 c) 1 := by
    refine .cons (entry2 c) (entry3 c) _ 0 2 i2 word2 rfl (access_none rfl) ?_ (.nil _)
    simp only [i2,exec]
    rw [entry_n_test]
    simp [Nat.not_lt.mpr hn,entry3,entry2,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]
  have firstSeg := first.segment c.contract.placed
  have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint
    c.contract.placed firstSeg.frame
  exact segment_trans c c.entry (entry2 c) (entry3 c) 2 1 firstSeg (tail.segment image)

theorem entry_cap_step (c : Context) : Trace c (entry3 c) (entry4 c) 1 := by
  refine .cons (entry3 c) (entry4 c) _ 0 3 i3 word3 rfl (access_none rfl) ?_ (.nil _)
  unfold i3
  rw [exec_cmp,operand_shift0]
  simp [entry4,entry3,entry2,entry1,State.read,State.readX,State.writeX,Width.bits,c.contract.capacity,
    pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]

theorem entry_cap_test (c : Context) : condition (entry4 c).flags 8 =
    decide (Lz4Spec.maxBytes < c.args.cap) := by
  change condition (addWithCarry (BitVec.ofNat 64 c.args.cap) (~~~(0x40000000#64)) true).2 8 = _
  rw [Machine.condition_hi]
  change decide (1073741824 < (BitVec.ofNat 64 c.args.cap).toNat) = _
  rw [(entry_sizes_faithful c.contract).2]
  rfl

theorem entry_pass_cap (c : Context) (hn : c.args.n ≤ Lz4Spec.maxBytes)
    (hc : c.args.cap ≤ Lz4Spec.maxBytes) : Segment c c.entry (entry5 c) 5 := by
  have first := entry_pass_n c hn
  have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint
    c.contract.placed first.frame
  have capSeg := (entry_cap_step c).segment image
  have fourth : Segment c c.entry (entry4 c) 4 :=
    segment_trans c c.entry (entry3 c) (entry4 c) 3 1 first capSeg
  have lastImage := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint
    c.contract.placed fourth.frame
  have tail : Trace c (entry4 c) (entry5 c) 1 := by
    refine .cons (entry4 c) (entry5 c) _ 0 4 i4 word4 rfl (access_none rfl) ?_ (.nil _)
    simp only [i4,exec]
    rw [entry_cap_test]
    simp [Nat.not_lt.mpr hc,entry5,entry4,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]
  exact segment_trans c c.entry (entry4 c) (entry5 c) 4 1 fourth (tail.segment lastImage)

theorem entry_answer_oversize (c : Context)
    (h : Lz4Spec.maxBytes < c.args.n ∨ Lz4Spec.maxBytes < c.args.cap) : c.answer = none := by
  simp only [Context.answer,Abstract.run]
  have hi : c.input.size = c.args.n := by simp [Context.input]
  rw [hi]
  rcases h with hn | hc
  · simp [hn]
  · simp [hc]

/-- [observed] Input oversize pays exactly five steps; capacity oversize pays at most seven. -/
theorem entry_oversize (c : Context)
    (over : Lz4Spec.maxBytes < c.args.n ∨ Lz4Spec.maxBytes < c.args.cap) :
    ∃ t k, k ≤ 7 ∧ k ≤ stepBound c.args ∧ Exit c c.entry t k ∧
      t.x 0 = 0x00000000ffffffff := by
  have ans := entry_answer_oversize c over
  by_cases hn : Lz4Spec.maxBytes < c.args.n
  · let s := {entry2 c with pc := pc c 234}
    have tail : Trace c (entry2 c) s 1 := by
      refine .cons (entry2 c) s _ 0 2 i2 word2 rfl (access_none rfl) ?_ (.nil _)
      simp only [i2,exec]
      rw [entry_n_test]
      simp [hn,s,entry2,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]
    have preSeg := (entry_first c).segment c.contract.placed
    have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint
      c.contract.placed preSeg.frame
    have seg : Segment c c.entry s 3 :=
      segment_trans c c.entry (entry2 c) s 2 1 preSeg (tail.segment image)
    obtain ⟨t,he,hw⟩ := refusal_after c s 3 seg rfl ans
    exact ⟨t,5,by decide,by have := entry_refusal_budget c.args; omega,he,hw⟩
  · have hc : Lz4Spec.maxBytes < c.args.cap := by rcases over with ho|ho; contradiction; exact ho
    let s := {entry4 c with pc := pc c 234}
    have preSeg := entry_pass_n c (by omega)
    have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint
      c.contract.placed preSeg.frame
    have fourth := segment_trans c c.entry (entry3 c) (entry4 c) 3 1 preSeg
      ((entry_cap_step c).segment image)
    have lastImage := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint
      c.contract.placed fourth.frame
    have tail : Trace c (entry4 c) s 1 := by
      refine .cons (entry4 c) s _ 0 4 i4 word4 rfl (access_none rfl) ?_ (.nil _)
      simp only [i4,exec]
      rw [entry_cap_test]
      simp [hc,s,entry4,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]
    have seg : Segment c c.entry s 5 :=
      segment_trans c c.entry (entry4 c) s 4 1 fourth (tail.segment lastImage)
    obtain ⟨t,he,hw⟩ := refusal_after c s 5 seg rfl ans
    exact ⟨t,7,by decide,entry_refusal_budget c.args,he,hw⟩

#print axioms entry_oversize
end Lz4W.Paths.E
