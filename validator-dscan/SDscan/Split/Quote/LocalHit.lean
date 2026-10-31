import SDscan.Split.Quote.Skip
import SDscan.Split.Quote.Hit

/-! [inferred] Match an arbitrary positive-mask block with the actual scalar
iterations and the scalar byte-load prefix. LF is permitted as the hit byte;
the common continuation still performs its original dispatch.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve the real 3677 continuation.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure HitAgree (s t : Arm64.State) : Prop where
  memory : s.mem = t.mem
  stack : s.sp = t.sp
  pc : s.pc = t.pc
  flags : s.flags = t.flags
  gp : ∀ r : Fin 31, r.val ≠ 8 → s.x r = t.x r
  vectors : ∀ r : Fin 32, 6 ≤ r.val → s.v r = t.v r

theorem classify_hit_agrees (s t : Arm64.State)
    (memory : s.mem = t.mem) (stack : s.sp = t.sp)
    (pc : t.pc = s.pc+2916)
    (shared : ∀ r : Fin 31, r.val ∉ [0,1,4,8,22] → s.x r = t.x r)
    (vectors : ∀ r : Fin 32, 6 ≤ r.val → s.v r = t.v r)
    (pointer : sourcePointer s = t.x 1)
    (quote : t.v 1 = splat 34) (escape : t.v 2 = splat 92) (lf : t.v 3 = splat 10)
    (short : blockBoundary (t.mem.readLE (t.x 1+t.x 11) 16) < 16)
    (inside : (t.x 11).toNat+blockBoundary (t.mem.readLE (t.x 1+t.x 11) 16) < (t.x 9).toNat) :
    HitAgree (execList (ordinaryRun (blockBoundary (t.mem.readLE (t.x 1+t.x 11) 16)) ++ one) s)
      (execList (classify++[vector 4407]++hit) t) := by
  generalize chosen : blockBoundary (t.mem.readLE (t.x 1+t.x 11) 16) = k at *
  have insideK : (t.x 11).toNat+k < (t.x 9).toNat := inside
  have cursor := shared 11 (by decide)
  have limit := shared 9 (by decide)
  have keep : ∀ i, i < k → keepByte (s.mem (sourcePointer s+s.x 11+BitVec.ofNat 64 i)) = true := by
    intro i hi
    have spec := blockBoundary_spec (t.mem.readLE (t.x 1+t.x 11) 16)
    rw [chosen] at spec
    have yes := spec.2.1 i hi
    rw [lane_load _ _ _ (by omega)] at yes
    simpa only [memory,pointer,cursor] using yes
  have skipped := scalar_skip s k (by rw [cursor,limit]; omega) keep
  generalize middleEq : execList (ordinaryRun k) s = middle at *
  have middleCursor : (middle.x 11).toNat = (t.x 11).toNat+k := by
    rw [skipped.cursor,cursor]
    exact Lower.add_toNat _ _ (by have bound := (t.x 9).isLt; omega)
  have middleGuard : middle.x 11 < middle.x 9 := by
    rw [BitVec.lt_def,middleCursor,skipped.gp 9 (by decide),limit]
    exact insideK
  have pointerMiddle : sourcePointer middle = t.x 1 := skipped.pointer.trans pointer
  have byte : sourceByte middle = (t.mem (t.x 1+(t.x 11+BitVec.ofNat 64 k))).setWidth 64 := by
    rw [sourceByte,skipped.memory,memory,pointerMiddle,skipped.cursor,cursor]
  have insideWord : t.x 11+BitVec.ofNat 64 k < t.x 9 := by
    rw [BitVec.lt_def,Lower.add_toNat _ _ (by have := (t.x 9).isLt; omega)]
    exact insideK
  rw [execList_append,middleEq,scalar_one_eq middle middleGuard]
  have hitResult := classify_hit t quote escape lf (by rw [chosen]; exact short)
    (by rw [chosen]; exact insideWord)
  rw [chosen] at hitResult
  rw [hitResult]
  have frame := classify_frame t
  generalize classifiedEq : execList classify t = classified at *
  have x1 : classified.x 1 = t.x 1 := frame.2.2.2.2.1 1 (by decide) (by decide)
  have x11 : classified.x 11 = t.x 11 := frame.2.2.2.2.1 11 (by decide) (by decide)
  have sameByte : (classified.mem (classified.x 1+(classified.x 11+BitVec.ofNat 64 k))).setWidth 64 = sourceByte middle := by
    rw [frame.1,x1,x11,byte]
  refine ⟨?_,?_,?_,?_,?_,?_⟩
  · change middle.mem = classified.mem
    exact skipped.memory.trans (memory.trans frame.1.symm)
  · change middle.sp = classified.sp
    exact skipped.stack.trans (stack.trans frame.2.2.1.symm)
  · change middle.pc+32 = (t.pc+56)+BitVec.ofInt 64 (-2940)
    rw [skipped.pc,pc]
    bv_omega
  · change quoteFlags (sourceByte middle) 34 = quoteFlags _ 34
    rw [sameByte]
  · intro r notEight
    have cases : r.val = 0 ∨ r.val = 1 ∨ r.val = 4 ∨ r.val = 11 ∨ r.val = 22 ∨
        r.val ∉ [0,1,4,8,11,22] := by simp; omega
    rcases cases with h | h | h | h | h | h
    · have eq : r = 0 := Fin.ext h
      subst r
      simp [afterOne,joined,Arm64.State.writeX,h,skipped.cursor,cursor,x11]
    · have eq : r = 1 := Fin.ext h
      subst r
      simp [afterOne,joined,Arm64.State.writeX,h,pointerMiddle,x1]
    · have eq : r = 4 := Fin.ext h
      subst r
      simp [afterOne,joined,Arm64.State.writeX,h,sameByte]
    · have eq : r = 11 := Fin.ext h
      subst r
      simp [afterOne,joined,Arm64.State.writeX,h,skipped.cursor,cursor,x11]
    · have eq : r = 22 := Fin.ext h
      subst r
      simp [afterOne,joined,Arm64.State.writeX,h,sameByte]
    · have absent : r.val ∉ [0,1,4,11,22] := by simp_all
      have present : r.val ∉ [0,1,4,8,22] := by simp_all
      have neqZero : r ≠ 0 := by intro eq; have := congrArg Fin.val eq; simp_all
      have neqOne : r ≠ 1 := by intro eq; have := congrArg Fin.val eq; simp_all
      have neqOneVal : r.val ≠ 1 := by simp_all
      have neqFour : r.val ≠ 4 := by simp_all
      have neqEleven : r.val ≠ 11 := by simp_all
      have neqTwentyTwo : r.val ≠ 22 := by simp_all
      have output := frame.2.2.2.2.1 r neqZero (by intro eq; exact notEight (congrArg Fin.val eq))
      simpa [afterOne,joined,Arm64.State.writeX,neqZero,neqOne,neqOneVal,neqFour,neqEleven,neqTwentyTwo] using
        (skipped.gp r absent).trans ((shared r present).trans output.symm)
  · intro r hi
    change middle.v r = classified.v r
    rw [skipped.vectors,vectors r hi]
    exact (frame.2.2.2.2.2 r
      (by intro eq; rw [eq] at hi; change 6 ≤ 0 at hi; omega)
      (by intro eq; rw [eq] at hi; change 6 ≤ 4 at hi; omega)
      (by intro eq; rw [eq] at hi; change 6 ≤ 5 at hi; omega)).symm

#print axioms classify_hit_agrees
end SDscan.Split.Quote
