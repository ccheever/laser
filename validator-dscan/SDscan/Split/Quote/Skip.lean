import SDscan.Split.Quote.Scalar
import SDscan.Split.Quote.Mask

/-! [inferred] Skip ordinary bytes in the actual scalar instructions. The
statement records all preserved registers and memory, rather than presuming
that the scalar loop's temporary values can be forgotten.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — scalar iterations matched by a vector block.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def ordinaryRun : Nat → List Arm64.Instr
  | 0 => []
  | k+1 => ordinaryRun k ++ (one ++ ordinaryTail)

structure ScanFrame (s t : Arm64.State) (k : Nat) : Prop where
  memory : t.mem = s.mem
  stack : t.sp = s.sp
  pc : t.pc = s.pc
  cursor : t.x 11 = s.x 11 + BitVec.ofNat 64 k
  gp : ∀ r : Fin 31, r.val ∉ [0,1,4,11,22] → t.x r = s.x r
  vectors : t.v = s.v

theorem scanFrame_zero (s : Arm64.State) : ScanFrame s s 0 := by
  exact ⟨rfl,rfl,rfl,by simp,fun _ _ => rfl,rfl⟩

theorem ScanFrame.pointer {s t : Arm64.State} {k : Nat} (frame : ScanFrame s t k) :
    sourcePointer t = sourcePointer s := by
  simp only [sourcePointer,frame.memory,frame.gp 6 (by decide)]

theorem afterOrdinary_frame (s : Arm64.State) : ScanFrame s (afterOrdinary s) 1 := by
  refine ⟨rfl,rfl,rfl,rfl,?_,rfl⟩
  intro r absent
  simp only [List.mem_cons,List.mem_singleton,not_or] at absent
  have zero : r ≠ 0 := by intro h; apply absent.1; exact congrArg Fin.val h
  simp [afterOrdinary,afterOne,Arm64.State.writeX,zero,absent.1,absent.2.1,
    absent.2.2.1,absent.2.2.2.1,absent.2.2.2.2]

theorem ScanFrame.trans {s t u : Arm64.State} {k j : Nat}
    (left : ScanFrame s t k) (right : ScanFrame t u j) : ScanFrame s u (k+j) := by
  refine ⟨right.memory.trans left.memory,right.stack.trans left.stack,
    right.pc.trans left.pc,?_,fun r h => (right.gp r h).trans (left.gp r h),
    right.vectors.trans left.vectors⟩
  rw [right.cursor,left.cursor,BitVec.ofNat_add,BitVec.add_assoc]

theorem keepByte_ordinary (b : Byte) (keep : keepByte b = true) :
    b.setWidth 64 ≠ 34#64 ∧ b.setWidth 64 ≠ 92#64 := by
  have neq : b ≠ 34#8 ∧ b ≠ 92#8 ∧ b ≠ 10#8 := by
    simpa [keepByte,Bool.and_eq_true,bne_iff_ne,and_assoc,BitVec.ofNat_eq_ofNat] using keep
  constructor
  · intro same
    have small := congrArg (BitVec.setWidth 8) same
    apply neq.1
    bv_omega
  · intro same
    have small := congrArg (BitVec.setWidth 8) same
    apply neq.2.1
    bv_omega

theorem scalar_skip (s : Arm64.State) (k : Nat)
    (inside : (s.x 11).toNat+k ≤ (s.x 9).toNat)
    (ordinary : ∀ i, i < k → keepByte (s.mem (sourcePointer s+s.x 11+BitVec.ofNat 64 i)) = true) :
    ScanFrame s (execList (ordinaryRun k) s) k := by
  induction k with
  | zero => exact scanFrame_zero s
  | succ k ih =>
    have previous := ih (by omega) (fun i hi => ordinary i (by omega))
    let middle := execList (ordinaryRun k) s
    have middleCursor : (middle.x 11).toNat = (s.x 11).toNat+k := by
      rw [previous.cursor]
      exact Lower.add_toNat _ _ (by have := (s.x 9).isLt; omega)
    have guard : middle.x 11 < middle.x 9 := by
      rw [BitVec.lt_def,middleCursor,previous.gp 9 (by decide)]
      omega
    have byte : sourceByte middle = (s.mem (sourcePointer s+s.x 11+BitVec.ofNat 64 k)).setWidth 64 := by
      rw [sourceByte,previous.memory,previous.pointer,previous.cursor,←BitVec.add_assoc]
    have good := keepByte_ordinary _ (ordinary k (by omega))
    have step := scalar_ordinary_eq middle guard (byte ▸ good.1) (byte ▸ good.2)
    rw [ordinaryRun,execList_append,step]
    exact previous.trans (afterOrdinary_frame middle)

#print axioms scalar_skip
end SDscan.Split.Quote
