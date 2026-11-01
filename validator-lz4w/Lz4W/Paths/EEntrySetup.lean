import Lz4W.Paths.EEntryZero

/-! [inferred] Setup preserves arbitrary scratch and clamps both shortcut margins.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — establish the one common head invariant.
-/
namespace Lz4W.Paths.E
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def entry8 (c : Context) : State := {(entry7 c).writeX 4 c.args.dst with pc := pc c 8}
def entry9 (c : Context) : State := {(entry8 c).writeX 5 c.args.dst with pc := pc c 9}
def entry10 (c : Context) : State := {(entry9 c).writeX 16 (BitVec.ofNat 64 c.args.n - 17) with pc := pc c 10}
def entry11 (c : Context) : State := {entry10 c with flags := (addWithCarry (BitVec.ofNat 64 c.args.n) (~~~(17#64)) true).2, pc := pc c 11}
def entry12 (c : Context) : State := {(entry11 c).writeX 16 (BitVec.ofNat 64 (c.args.n-17)) with pc := pc c 12}
def entry13 (c : Context) : State := {(entry12 c).writeX 16 (ptr c.args.src (c.args.n-17)) with pc := pc c 13}
def entry14 (c : Context) : State := {(entry13 c).writeX 17 (BitVec.ofNat 64 c.args.cap - 32) with pc := pc c 14}
def entry15 (c : Context) : State := {entry14 c with flags := (addWithCarry (BitVec.ofNat 64 c.args.cap) (~~~(32#64)) true).2, pc := pc c 15}
def entry16 (c : Context) : State := {(entry15 c).writeX 17 (BitVec.ofNat 64 (c.args.cap-32)) with pc := pc c 16}
def entry17 (c : Context) : State := {(entry16 c).writeX 17 (ptr c.args.dst (c.args.cap-32)) with pc := pc c 17}
def entry18 (c : Context) : State := {(entry17 c).writeX 1 (ptr c.args.src c.args.n) with pc := pc c 18}
def entry19 (c : Context) : State := {(entry18 c).writeX 3 (ptr c.args.dst c.args.cap) with pc := pc c 19}

private theorem clamp (n k : Nat) (hk : k < 2^64) :
    (if decide (k ≤ n) then BitVec.ofNat 64 n - BitVec.ofNat 64 k else 0#64) =
      BitVec.ofNat 64 (n-k) := by
  by_cases h : k ≤ n
  · simp only [h,decide_true,↓reduceIte]
    exact BitVec.ofNat_sub_ofNat_of_le n k hk h
  · simp [h,Nat.sub_eq_zero_of_le (by omega : n ≤ k)]

private theorem entry11_test (c : Context) : condition (entry11 c).flags 2 = decide (17 ≤ c.args.n) := by
  change condition (addWithCarry (BitVec.ofNat 64 c.args.n) (~~~(17#64)) true).2 2 = _
  rw [Machine.condition_hs]
  change decide (17 ≤ (BitVec.ofNat 64 c.args.n).toNat) = _
  rw [(entry_sizes_faithful c.contract).1]

private theorem entry15_test (c : Context) : condition (entry15 c).flags 2 = decide (32 ≤ c.args.cap) := by
  change condition (addWithCarry (BitVec.ofNat 64 c.args.cap) (~~~(32#64)) true).2 2 = _
  rw [Machine.condition_hs]
  change decide (32 ≤ (BitVec.ofNat 64 c.args.cap).toNat) = _
  rw [(entry_sizes_faithful c.contract).2]

private theorem setup7 (c : Context) : exec i7 (entry7 c) = entry8 c := by
  simp [i7,execLogical,entry8,entry7,entry6,entry5,entry4,entry3,entry2,entry1,State.read,State.readX,State.write,State.writeX,Width.bits,operand,shift,BitVec.shiftLeft_zero,c.contract.src,c.contract.length,c.contract.dst,c.contract.capacity,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]

private theorem setup8 (c : Context) : exec i8 (entry8 c) = entry9 c := by
  simp [i8,execLogical,entry9,entry8,entry7,entry6,entry5,entry4,entry3,entry2,entry1,State.read,State.readX,State.write,State.writeX,Width.bits,operand,shift,BitVec.shiftLeft_zero,c.contract.src,c.contract.length,c.contract.dst,c.contract.capacity,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]

private theorem setup9 (c : Context) : exec i9 (entry9 c) = entry10 c := by
  unfold i9
  rw [exec_sub]
  simp [entry10,entry9,entry8,entry7,entry6,entry5,entry4,entry3,entry2,entry1,State.read,State.readX,State.write,State.writeX,Width.bits,operand,shift,BitVec.shiftLeft_zero,c.contract.src,c.contract.length,c.contract.dst,c.contract.capacity,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]

private theorem setup10 (c : Context) : exec i10 (entry10 c) = entry11 c := by
  unfold i10
  rw [exec_cmp]
  simp [entry11,entry10,entry9,entry8,entry7,entry6,entry5,entry4,entry3,entry2,entry1,State.read,State.readX,State.write,State.writeX,Width.bits,operand,shift,BitVec.shiftLeft_zero,c.contract.src,c.contract.length,c.contract.dst,c.contract.capacity,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]

private theorem setup11 (c : Context) : exec i11 (entry11 c) = entry12 c := by
  unfold i11
  rw [Lower.exec_select,entry11_test]
  simp [entry12,entry11,entry10,entry9,entry8,entry7,entry6,entry5,entry4,entry3,entry2,entry1,State.read,State.readX,State.write,State.writeX,Width.bits,operand,shift,BitVec.shiftLeft_zero,c.contract.src,c.contract.length,c.contract.dst,c.contract.capacity,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]
  have he := clamp c.args.n 17 (by decide)
  simp only [decide_eq_true_eq] at he
  funext i
  by_cases hi : i.val = 16
  · simpa only [hi,↓reduceIte] using he
  · simp only [hi,↓reduceIte]

private theorem setup12 (c : Context) : exec i12 (entry12 c) = entry13 c := by
  unfold i12
  rw [exec_add,operand_shift0]
  simp [entry13,entry12,entry11,entry10,entry9,entry8,entry7,entry6,entry5,entry4,entry3,entry2,entry1,State.read,State.readX,State.write,State.writeX,Width.bits,operand,shift,BitVec.shiftLeft_zero,c.contract.src,c.contract.length,c.contract.dst,c.contract.capacity,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]

private theorem setup13 (c : Context) : exec i13 (entry13 c) = entry14 c := by
  unfold i13
  rw [exec_sub]
  simp [entry14,entry13,entry12,entry11,entry10,entry9,entry8,entry7,entry6,entry5,entry4,entry3,entry2,entry1,State.read,State.readX,State.write,State.writeX,Width.bits,operand,shift,BitVec.shiftLeft_zero,c.contract.src,c.contract.length,c.contract.dst,c.contract.capacity,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]

private theorem setup14 (c : Context) : exec i14 (entry14 c) = entry15 c := by
  unfold i14
  rw [exec_cmp]
  simp [entry15,entry14,entry13,entry12,entry11,entry10,entry9,entry8,entry7,entry6,entry5,entry4,entry3,entry2,entry1,State.read,State.readX,State.write,State.writeX,Width.bits,operand,shift,BitVec.shiftLeft_zero,c.contract.src,c.contract.length,c.contract.dst,c.contract.capacity,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]

private theorem setup15 (c : Context) : exec i15 (entry15 c) = entry16 c := by
  unfold i15
  rw [Lower.exec_select,entry15_test]
  simp [entry16,entry15,entry14,entry13,entry12,entry11,entry10,entry9,entry8,entry7,entry6,entry5,entry4,entry3,entry2,entry1,State.read,State.readX,State.write,State.writeX,Width.bits,operand,shift,BitVec.shiftLeft_zero,c.contract.src,c.contract.length,c.contract.dst,c.contract.capacity,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]
  have he := clamp c.args.cap 32 (by decide)
  simp only [decide_eq_true_eq] at he
  funext i
  by_cases hi : i.val = 17
  · simpa only [hi,↓reduceIte] using he
  · simp only [hi,↓reduceIte]

private theorem setup16 (c : Context) : exec i16 (entry16 c) = entry17 c := by
  unfold i16
  rw [exec_add,operand_shift0]
  simp [entry17,entry16,entry15,entry14,entry13,entry12,entry11,entry10,entry9,entry8,entry7,entry6,entry5,entry4,entry3,entry2,entry1,State.read,State.readX,State.write,State.writeX,Width.bits,operand,shift,BitVec.shiftLeft_zero,c.contract.src,c.contract.length,c.contract.dst,c.contract.capacity,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]

private theorem setup17 (c : Context) : exec i17 (entry17 c) = entry18 c := by
  unfold i17
  rw [exec_add,operand_shift0]
  simp [entry18,entry17,entry16,entry15,entry14,entry13,entry12,entry11,entry10,entry9,entry8,entry7,entry6,entry5,entry4,entry3,entry2,entry1,State.read,State.readX,State.write,State.writeX,Width.bits,operand,shift,BitVec.shiftLeft_zero,c.contract.src,c.contract.length,c.contract.dst,c.contract.capacity,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]

private theorem setup18 (c : Context) : exec i18 (entry18 c) = entry19 c := by
  unfold i18
  rw [exec_add,operand_shift0]
  simp [entry19,entry18,entry17,entry16,entry15,entry14,entry13,entry12,entry11,entry10,entry9,entry8,entry7,entry6,entry5,entry4,entry3,entry2,entry1,State.read,State.readX,State.write,State.writeX,Width.bits,operand,shift,BitVec.shiftLeft_zero,c.contract.src,c.contract.length,c.contract.dst,c.contract.capacity,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]

theorem entry_setup_segment (c : Context) : Segment c (entry7 c) (entry19 c) 12 := by
  have image : Placed c.base (entry7 c).mem := c.contract.placed
  apply Trace.segment (image := image)
  refine .cons (entry7 c) (entry8 c) _ 11 7 i7 word7 rfl (access_none rfl) (setup7 c) ?_
  refine .cons (entry8 c) (entry9 c) _ 10 8 i8 word8 rfl (access_none rfl) (setup8 c) ?_
  refine .cons (entry9 c) (entry10 c) _ 9 9 i9 word9 rfl (access_none rfl) (setup9 c) ?_
  refine .cons (entry10 c) (entry11 c) _ 8 10 i10 word10 rfl (access_none rfl) (setup10 c) ?_
  refine .cons (entry11 c) (entry12 c) _ 7 11 i11 word11 rfl (access_none rfl) (setup11 c) ?_
  refine .cons (entry12 c) (entry13 c) _ 6 12 i12 word12 rfl (access_none rfl) (setup12 c) ?_
  refine .cons (entry13 c) (entry14 c) _ 5 13 i13 word13 rfl (access_none rfl) (setup13 c) ?_
  refine .cons (entry14 c) (entry15 c) _ 4 14 i14 word14 rfl (access_none rfl) (setup14 c) ?_
  refine .cons (entry15 c) (entry16 c) _ 3 15 i15 word15 rfl (access_none rfl) (setup15 c) ?_
  refine .cons (entry16 c) (entry17 c) _ 2 16 i16 word16 rfl (access_none rfl) (setup16 c) ?_
  refine .cons (entry17 c) (entry18 c) _ 1 17 i17 word17 rfl (access_none rfl) (setup17 c) ?_
  refine .cons (entry18 c) (entry19 c) _ 0 18 i18 word18 rfl (access_none rfl) (setup18 c) ?_
  exact .nil _

/-- [observed] Successful setup establishes the frozen head relation over the original source snapshot. -/
theorem entry_setup_inv (c : Context)
    (limits : c.args.n ≤ Lz4Spec.maxBytes ∧ c.args.cap ≤ Lz4Spec.maxBytes)
    (hn : c.args.n ≠ 0) (hc : c.args.cap ≠ 0) :
    HeadInv c (Abstract.head 0 ByteArray.empty none) (entry19 c) := by
  have first := entry_pass_nonzero c limits hn hc
  have seg : Segment c c.entry (entry19 c) 19 :=
    segment_trans c c.entry (entry7 c) (entry19 c) 7 12 first (entry_setup_segment c)
  refine ⟨limits,by simp [Abstract.head],by simp [Abstract.head],?_,rfl,by trivial,?_,?_,
    by trivial,?_,?_,?_,seg.frame,seg.abi,?_⟩
  · intro start hs
    simp [Abstract.head] at hs
  · change 0 < c.args.n
    omega
  · simp [Cursors,Abstract.head,entry19,entry18,entry17,entry16,entry15,entry14,entry13,entry12,entry11,entry10,entry9,entry8,entry7,entry6,entry5,entry4,entry3,entry2,entry1,State.writeX,
      c.contract.src,c.contract.dst,ptr_zero]
  · rfl
  · rfl
  · exact c.contract.placed
  · change (do
      let out ← Abstract.loop c.input c.args.cap 0 ByteArray.empty none
      if out.size ≤ c.args.cap then some out else none) = Abstract.run c.input c.args.cap
    have hi : c.input.size = c.args.n := by simp [Context.input]
    simp only [Abstract.run,hi,hn,Nat.not_lt.mpr limits.1,Nat.not_lt.mpr limits.2,
      hc,false_or,↓reduceIte]

/-- [observed] Nineteen actual entry steps and the first credit fit the frozen whole-call budget. -/
theorem entry_initialized (c : Context)
    (limits : c.args.n ≤ Lz4Spec.maxBytes ∧ c.args.cap ≤ Lz4Spec.maxBytes)
    (hn : c.args.n ≠ 0) (hc : c.args.cap ≠ 0) :
    ∃ cut a s k, Segment c c.entry s k ∧ LoopInv c cut a s ∧
      k + credit c cut a ≤ stepBound c.args := by
  refine ⟨.token,Abstract.head 0 ByteArray.empty none,entry19 c,19,?_,
    entry_setup_inv c limits hn hc,?_⟩
  · exact segment_trans c c.entry (entry7 c) (entry19 c) 7 12
      (entry_pass_nonzero c limits hn hc) (entry_setup_segment c)
  · simp only [credit,cutWeight,Abstract.head,ByteArray.size_empty,Nat.sub_zero,stepBound]
    omega

#print axioms entry_setup_inv
#print axioms entry_initialized
end Lz4W.Paths.E
