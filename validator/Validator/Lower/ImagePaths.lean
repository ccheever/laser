import Validator.Lower.BranchPaths
import Validator.Lower.Blocks

/-!
[inferred] Static paths of this image, with frames at each store.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive block fetches.
-/
namespace Validator.Lower
open Showcase.IdentStep
set_option maxRecDepth 8192
set_option maxHeartbeats 100000
set_option backward.isDefEq.respectTransparency false

theorem constants_framed (base : Addr) (out : Region) (s : Arm64.State)
    (hpc : s.pc = base + BitVec.ofNat 64 0) :
    FramedPath base out (trace constants s) s := by
  have ht : trace constants s = code constants := rfl
  rw [ht]
  exact segment_framed base out 0 (code constants) (by decide) (by decide) s hpc

theorem spaceBody_framed (base : Addr) (out : Region) (s : Arm64.State)
    (hpc : s.pc = base + BitVec.ofNat 64 44) :
    FramedPath base out (trace spaceBody s) s := by
  have ht : trace spaceBody s = code spaceBody := rfl
  rw [ht]
  exact segment_framed base out 11 (code spaceBody) (by decide) (by decide) s hpc

theorem identBody_framed (base : Addr) (out : Region) (s : Arm64.State)
    (hpc : s.pc = base + BitVec.ofNat 64 172) :
    FramedPath base out (trace identBody s) s := by
  have ht : trace identBody s = code identBody := rfl
  rw [ht]
  exact segment_framed base out 43 (code identBody) (by decide) (by decide) s hpc

theorem starts_framed (base : Addr) (out : Region) (s : Arm64.State)
    (hpc : s.pc = base + 96) : FramedPath base out (trace starts s) s :=
  trace_framed starts (by decide) (by decide) base out 24 (by decide) s hpc

-- [inferred] Stores are isolated so their byte frames do not unfold packing arithmetic.
def emitPrefix : List Arm64.Instr := (IdentImage.intended.drop 72).take 2
def emitMiddle : List Arm64.Instr := (IdentImage.intended.drop 75).take 7

theorem store_framed (a : Showcase.Spec.Args) (base : Addr) (j : Fin IdentImage.words.length)
    (d r : Arm64.Reg) (off : Nat) (s : Arm64.State)
    (hi : IdentImage.intended[j.val]'(by have := j.isLt; simpa [IdentImage.words, IdentImage.intended] using this) = .memory false .x d r (.offset 0))
    (hpc : s.pc = base + BitVec.ofNat 64 (4*j.val))
    (ha : s.readX r true = a.out + BitVec.ofNat 64 off)
    (hn : a.out.toNat+16 < 2^64) (hb : off+8 ≤ 16) :
    FramedPath base (outputRegion a) [.memory false .x d r (.offset 0)] s := by
  refine ⟨⟨j,hpc,hi⟩,?_,trivial⟩
  simp only [exec_memory, Arm64.execMemory, Arm64.address, Arm64.writeback,
    Bool.false_eq_true, ↓reduceIte, size_beq, Arm64.Size.bytes, BitVec.add_zero, ha]
  have hz : a.out + BitVec.ofNat 64 off + (0 : Addr) = a.out + BitVec.ofNat 64 off := by
    exact BitVec.add_zero _
  rw [hz]
  exact writeLE_outside s.mem a.out 8 off _ hn hb

set_option maxHeartbeats 100000 in
set_option backward.isDefEq.respectTransparency true in
theorem emit_framed (a : Showcase.Spec.Args) (base : Addr) (s : Arm64.State)
    (hpc : s.pc = base + 288) (h2 : s.readX 2 true = a.out)
    (hn : a.out.toNat+16 < 2^64) :
    FramedPath base (outputRegion a) (trace emit s) s := by
  have ht : trace emit s = emitPrefix ++ [.memory false .x 11 2 (.offset 0)] ++
      emitMiddle ++ [.memory false .x 12 6 (.offset 0)] := rfl
  rw [ht]
  let s1 := execList emitPrefix s
  let s2 := Arm64.exec (.memory false .x 11 2 (.offset 0)) s1
  let s3 := execList emitMiddle s2
  have hp1 : s1.pc = base+296 := by
    rw [(plainList_effect emitPrefix (by decide) s).2, hpc]
    simp [emitPrefix,IdentImage.intended,BitVec.add_assoc]
  have h21 : s1.readX 2 true = a.out := by
    let p := Showcase.block [i (.lsl 11 1 32), i (.bin .or 11 11 (.reg 7))]
    have hsim : view s1 = eval p (view s) := trace_semantics p (by decide) s
    change (view s1).x 2 = a.out
    rw [hsim]
    have h2v : (view s).x 2 = a.out := h2
    simpa [p,Showcase.block,i,eval,Showcase.Instr.eval,Showcase.State.setX] using h2v
  have hp2 : s2.pc = base+300 := by simp [s2,hp1,BitVec.add_assoc]
  have hp3 : s3.pc = base+328 := by
    rw [(plainList_effect emitMiddle (by decide) s2).2,hp2]
    simp [emitMiddle,IdentImage.intended,BitVec.add_assoc]
  have h63 : s3.readX 6 true = a.out+8 := by
    let p := Showcase.block [
      i (.lsl 11 1 32), i (.bin .or 11 11 (.reg 7)), i (.store .x 11 2),
      i (.bin .sub 10 7 (.reg 4)), i (.bin .add 10 10 (imm 1)),
      i (.lsl 12 10 40), i (.bin .or 12 12 (.reg 3)),
      i (.movWide 10 1 2), i (.bin .or 12 12 (.reg 10)), i (.bin .add 6 2 (imm 8))]
    have hsim : view s3 = eval p (view s) := by
      have htrace : trace p s = emitPrefix ++ [.memory false .x 11 2 (.offset 0)] ++ emitMiddle := rfl
      simpa only [htrace,execList_append,execList_cons,execList_nil,s3,s2,s1] using
        trace_semantics p (by decide) s
    change (view s3).x 6 = a.out+8
    rw [hsim]
    have h2v : (view s).x 2 = a.out := h2
    simp [p,Showcase.block,i,imm,eval,Showcase.Instr.eval,Showcase.State.setX,
      Showcase.IntOp.eval,Showcase.Arg.eval,h2v]
  rw [framed_append, framed_append, framed_append]
  refine ⟨⟨⟨segment_framed base _ 72 emitPrefix (by decide) (by decide) s hpc,
    store_framed a base ⟨74,by decide⟩ 11 2 0 s1 rfl hp1 (by simpa using h21) hn (by decide)⟩,
    segment_framed base _ 75 emitMiddle (by decide) (by decide) s2 hp2⟩,
    store_framed a base ⟨82,by decide⟩ 12 6 8 s3 rfl hp3 h63 hn (by decide)⟩

end Validator.Lower
