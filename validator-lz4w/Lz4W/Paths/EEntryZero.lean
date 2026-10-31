import Lz4W.Paths.EEntryStart

/-! [inferred] Empty-source and zero-capacity entry paths.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — only the single zero byte is canonical at capacity zero.
-/
namespace Lz4W.Paths.E
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option linter.unusedSimpArgs false
set_option backward.isDefEq.respectTransparency false

theorem entry_nonzero_n (c : Context) (hn : c.args.n ≠ 0) : BitVec.ofNat 64 c.args.n ≠ 0 := by
  intro he
  have ht := congrArg BitVec.toNat he
  rw [(entry_sizes_faithful c.contract).1] at ht
  exact hn ht

theorem entry_nonzero_cap (c : Context) (hc : c.args.cap ≠ 0) : BitVec.ofNat 64 c.args.cap ≠ 0 := by
  intro he
  have ht := congrArg BitVec.toNat he
  rw [(entry_sizes_faithful c.contract).2] at ht
  exact hc ht

/-- [observed] Empty source reaches the common two-word refusal without a data load. -/
theorem entry_empty (c : Context) (hn : c.args.n = 0)
    (hc : c.args.cap ≤ Lz4Spec.maxBytes) :
    ∃ t k, k ≤ stepBound c.args ∧ Exit c c.entry t k := by
  have preSeg := entry_pass_cap c (by rw [hn]; exact Nat.zero_le _) hc
  let s := {entry5 c with pc := pc c 234}
  have trace : Trace c (entry5 c) s 1 := by
    refine .cons (entry5 c) s _ 0 5 i5 word5 rfl (access_none rfl) ?_ (.nil _)
    simp [i5,exec,State.read,State.readX,Width.bits,entry5,entry4,entry3,entry2,entry1,
      State.writeX,c.contract.length,hn,s,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]
  have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint
    c.contract.placed preSeg.frame
  have seg : Segment c c.entry s 6 :=
    segment_trans c c.entry (entry5 c) s 5 1 preSeg (trace.segment image)
  have answer : c.answer = none := by
    simp [Context.answer,Abstract.run,Context.input,hn]
  obtain ⟨t,he,_⟩ := refusal_after c s 6 seg rfl answer
  exact ⟨t,8,by unfold stepBound; omega,he⟩

theorem entry_pass_nonempty (c : Context) (limits : c.args.n ≤ Lz4Spec.maxBytes ∧
    c.args.cap ≤ Lz4Spec.maxBytes) (hn : c.args.n ≠ 0) :
    Segment c c.entry (entry6 c) 6 := by
  have preSeg := entry_pass_cap c limits.1 limits.2
  have trace : Trace c (entry5 c) (entry6 c) 1 := by
    refine .cons (entry5 c) (entry6 c) _ 0 5 i5 word5 rfl (access_none rfl) ?_ (.nil _)
    simp [i5,exec,State.read,State.readX,Width.bits,entry5,entry4,entry3,entry2,entry1,
      State.writeX,c.contract.length,entry_nonzero_n c hn,entry6,pc,ptr,
      BitVec.add_assoc,← BitVec.ofNat_add]
    exact entry_nonzero_n c hn
  have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint
    c.contract.placed preSeg.frame
  exact segment_trans c c.entry (entry5 c) (entry6 c) 5 1 preSeg (trace.segment image)

theorem entry_pass_nonzero (c : Context) (limits : c.args.n ≤ Lz4Spec.maxBytes ∧
    c.args.cap ≤ Lz4Spec.maxBytes) (hn : c.args.n ≠ 0) (hc : c.args.cap ≠ 0) :
    Segment c c.entry (entry7 c) 7 := by
  have preSeg := entry_pass_nonempty c limits hn
  have trace : Trace c (entry6 c) (entry7 c) 1 := by
    refine .cons (entry6 c) (entry7 c) _ 0 6 i6 word6 rfl (access_none rfl) ?_ (.nil _)
    simp [i6,exec,State.read,State.readX,Width.bits,entry6,entry5,entry4,entry3,entry2,entry1,
      State.writeX,c.contract.capacity,entry_nonzero_cap c hc,entry7,pc,ptr,
      BitVec.add_assoc,← BitVec.ofNat_add]
    exact entry_nonzero_cap c hc
  have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint
    c.contract.placed preSeg.frame
  exact segment_trans c c.entry (entry6 c) (entry7 c) 6 1 preSeg (trace.segment image)

@[simp] theorem bytes_one (m : Mem) (base : Addr) :
    bytes m base 1 = ⟨#[UInt8.ofNat (m base).toNat]⟩ := by
  simp [bytes,Array.ofFn_succ,ptr_zero]

private theorem canonical_iff (c : Context) : c.input = ⟨#[0]⟩ ↔
    c.args.n = 1 ∧ c.entry.mem c.args.src = 0#8 := by
  constructor
  · intro he
    have hs := congrArg ByteArray.size he
    have hn : c.args.n = 1 := by
      change c.input.size = 1 at hs
      simpa only [Context.input,bytes_size] using hs
    refine ⟨hn,?_⟩
    change bytes c.entry.mem c.args.src c.args.n = _ at he
    rw [hn,bytes_one] at he
    have hb := congrArg (fun b : ByteArray => b[0]!.toNat) he
    change (UInt8.ofNat (c.entry.mem c.args.src).toNat).toNat = 0 at hb
    apply BitVec.eq_of_toNat_eq
    change (c.entry.mem c.args.src).toNat = 0
    simpa only [UInt8.toNat_ofNat',Nat.mod_eq_of_lt (c.entry.mem c.args.src).isLt] using hb
  · rintro ⟨hn,hb⟩
    simp only [Context.input,hn,bytes_one,hb]
    rfl

private theorem zero_answer (c : Context) (hn : c.args.n ≠ 0)
    (limit : c.args.n ≤ Lz4Spec.maxBytes) (hc : c.args.cap = 0) :
    c.answer = if c.args.n = 1 ∧ c.entry.mem c.args.src = 0#8 then some ByteArray.empty else none := by
  have hi : c.input.size = c.args.n := by simp [Context.input]
  simp only [Context.answer,Abstract.run,hi,hn,Nat.not_lt.mpr limit,hc,
    show ¬(0 > Lz4Spec.maxBytes) from by simp [Lz4Spec.maxBytes],false_or,↓reduceIte,
    canonical_iff]

def zero245 (c : Context) : State := {entry6 c with pc := pc c 245}
def zero246 (c : Context) : State :=
  {zero245 c with
    flags := (addWithCarry (BitVec.ofNat 64 c.args.n) (~~~(1#64)) true).2
    pc := pc c 246}
def zero247 (c : Context) : State := {zero246 c with pc := pc c 247}
def zero248 (c : Context) : State :=
  {(zero247 c).writeX 0 ((c.entry.mem c.args.src).setWidth 64) with pc := pc c 248}
def zero249 (c : Context) : State := {zero248 c with pc := pc c 249}

private theorem zero246_test (c : Context) : condition (zero246 c).flags 1 = decide (c.args.n ≠ 1) := by
  change condition (addWithCarry (BitVec.ofNat 64 c.args.n) (~~~(1#64)) true).2 1 = _
  have he := Lower.condition_sub .ne (BitVec.ofNat 64 c.args.n) (1#64)
  change condition (addWithCarry (BitVec.ofNat 64 c.args.n) (~~~(1#64)) true).2 1 = _ at he
  rw [he]
  apply Bool.eq_iff_iff.mpr
  simp only [bne_iff_ne,decide_eq_true_eq]
  have hi : BitVec.ofNat 64 c.args.n = 1#64 ↔ c.args.n = 1 := by
    constructor
    · intro hv
      have ht := congrArg BitVec.toNat hv
      rw [(entry_sizes_faithful c.contract).1] at ht
      exact ht
    · intro hv
      rw [hv]
  exact not_congr hi

private theorem zero_prefix (c : Context) (hn : c.args.n ≠ 0)
    (limit : c.args.n ≤ Lz4Spec.maxBytes) (hc : c.args.cap = 0) :
    Segment c c.entry (zero246 c) 8 := by
  have preSeg := entry_pass_nonempty c ⟨limit,by rw [hc]; exact Nat.zero_le _⟩ hn
  have rest : Trace c (entry6 c) (zero246 c) 2 := by
    refine .cons (entry6 c) (zero245 c) _ 1 6 i6 word6 rfl (access_none rfl) ?_ ?_
    · simp [i6,exec,State.read,State.readX,Width.bits,zero245,entry6,entry5,entry4,
        entry3,entry2,entry1,State.writeX,c.contract.capacity,hc,pc,ptr,
        BitVec.add_assoc,← BitVec.ofNat_add]
    refine .cons (zero245 c) (zero246 c) _ 0 245 i245 word245 rfl (access_none rfl) ?_ (.nil _)
    unfold i245
    rw [exec_cmp]
    simp [zero246,zero245,entry6,entry5,entry4,entry3,entry2,entry1,State.read,
      State.readX,State.writeX,Width.bits,operand,c.contract.length,pc,ptr,
      BitVec.add_assoc,← BitVec.ofNat_add]
  have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint
    c.contract.placed preSeg.frame
  exact segment_trans c c.entry (entry6 c) (zero246 c) 6 2 preSeg (rest.segment image)

/-- [observed] Capacity zero returns empty only for the single zero source byte. -/
theorem entry_zero_capacity (c : Context) (hn : c.args.n ≠ 0)
    (limit : c.args.n ≤ Lz4Spec.maxBytes) (hc : c.args.cap = 0) :
    ∃ t k, k ≤ stepBound c.args ∧ Exit c c.entry t k := by
  have preSeg := zero_prefix c hn limit hc
  have ans := zero_answer c hn limit hc
  have image : Placed c.base (zero246 c).mem := c.contract.placed
  by_cases one : c.args.n = 1
  · have first : Trace c (zero246 c) (zero247 c) 1 := by
      refine .cons (zero246 c) (zero247 c) _ 0 246 i246 word246 rfl (access_none rfl) ?_ (.nil _)
      simp only [i246,exec]
      rw [zero246_test]
      simp [one,zero247,zero246,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]
    have seg9 : Segment c c.entry (zero247 c) 9 :=
      segment_trans c c.entry (zero246 c) (zero247 c) 8 1 preSeg (first.segment image)
    have access : AccessSafe c.args i247 (zero247 c) := by
      apply access_load_source c.args (zero247 c) .b 0 0 (.offset 0) 0
      · simp [address,State.readX,zero247,zero246,zero245,entry6,entry5,entry4,
          entry3,entry2,entry1,State.writeX,c.contract.src,ptr_zero]
      · exact c.contract.srcNoWrap
      · simp [one,Size.bytes]
    have load : Trace c (zero247 c) (zero248 c) 1 := by
      refine .cons (zero247 c) (zero248 c) _ 0 247 i247 word247 rfl access ?_ (.nil _)
      simp [i247,execMemory,address,writeback,zero248,zero247,zero246,zero245,
        entry6,entry5,entry4,entry3,entry2,entry1,State.writeX,State.readX,
        Size.bytes,c.contract.src,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]
    have seg10 : Segment c c.entry (zero248 c) 10 :=
      segment_trans c c.entry (zero247 c) (zero248 c) 9 1 seg9 (load.segment c.contract.placed)
    by_cases byte : c.entry.mem c.args.src = 0#8
    · have last : Trace c (zero248 c) (zero249 c) 1 := by
        refine .cons (zero248 c) (zero249 c) _ 0 248 i248 word248 rfl (access_none rfl) ?_ (.nil _)
        simp [i248,exec,zero249,zero248,State.read,State.readX,State.writeX,
          Width.bits,byte,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]
      have seg11 : Segment c c.entry (zero249 c) 11 :=
        segment_trans c c.entry (zero248 c) (zero249 c) 10 1 seg10 (last.segment c.contract.placed)
      have observation : Observation c.args c.entry (zero249 c) c.answer := by
        rw [ans]
        simp only [one,byte,and_self,↓reduceIte]
        refine ⟨?_,?_,?_,seg11.frame,seg11.abi⟩
        · simp [zero249,zero248,State.writeX,byte,resultWord]
        · simp [zero249,zero248,State.writeX,byte]
        · intro out he
          cases he
          exact ⟨by simp, rfl⟩
      obtain ⟨t,he⟩ := return_after c (zero249 c) 11 249 seg11 word249 rfl observation
      exact ⟨t,12,by unfold stepBound; omega,he⟩
    · let s := {zero248 c with pc := pc c 234}
      have test : ((zero248 c).read .w32 0 != 0) = true := by
        simp [zero248,State.read,State.readX,State.writeX,Width.bits,
          BitVec.setWidth_setWidth_of_le]
        intro he
        apply byte
        have ht := congrArg (fun v : BitVec 32 => v.setWidth 8) he
        simpa [BitVec.setWidth_setWidth_of_le] using ht
      have last : Trace c (zero248 c) s 1 := by
        refine .cons (zero248 c) s _ 0 248 i248 word248 rfl (access_none rfl) ?_ (.nil _)
        simp only [i248,exec]
        rw [test]
        simp [s,zero248,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]
      have seg11 : Segment c c.entry s 11 :=
        segment_trans c c.entry (zero248 c) s 10 1 seg10 (last.segment c.contract.placed)
      have answer : c.answer = none := by simp [ans,byte]
      obtain ⟨t,he,_⟩ := refusal_after c s 11 seg11 rfl answer
      exact ⟨t,13,by unfold stepBound; omega,he⟩
  · let s := {zero246 c with pc := pc c 234}
    have last : Trace c (zero246 c) s 1 := by
      refine .cons (zero246 c) s _ 0 246 i246 word246 rfl (access_none rfl) ?_ (.nil _)
      simp only [i246,exec]
      rw [zero246_test]
      simp [one,s,zero246,pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]
    have seg9 : Segment c c.entry s 9 :=
      segment_trans c c.entry (zero246 c) s 8 1 preSeg (last.segment image)
    have answer : c.answer = none := by simp [ans,one]
    obtain ⟨t,he,_⟩ := refusal_after c s 9 seg9 rfl answer
    exact ⟨t,11,by unfold stepBound; omega,he⟩

#print axioms entry_zero_capacity
#print axioms entry_empty
#print axioms entry_pass_nonzero
end Lz4W.Paths.E
