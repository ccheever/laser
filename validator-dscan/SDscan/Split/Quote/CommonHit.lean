import SDscan.Split.Quote.LoadJoin
import SDscan.Split.Quote.Hit
import SDscan.Split.Quote.Skip

/-! [inferred] A vector hit matches the scalar skip on the two actual image
memories. Canonical source-region separation supplies equality of all bytes
in the Q load, including the LF padding.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compare source and target states without equal code bytes.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem quote_bytes (run : Run 2) (s t : Arm64.State)
    (heap : CommonMemory run.a s.mem t.mem) (pointer : sourcePointer s = t.x 1)
    (source : t.x 1 = run.a.source) (cursor : s.x 11 = t.x 11)
    (bound : (t.x 11).toNat ≤ run.a.n) (i : Nat) (inside : i < 16) :
    s.mem (sourcePointer s+s.x 11+BitVec.ofNat 64 i) = t.mem (t.x 1+t.x 11+BitVec.ofNat 64 i) := by
  rw [pointer,cursor]
  apply heap
  have address : t.x 1+t.x 11+BitVec.ofNat 64 i = run.a.source+BitVec.ofNat 64 ((t.x 11).toNat+i) := by
    rw [source,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc]
  rw [address]
  exact source_common run ((t.x 11).toNat+i) (by omega)

theorem common_hit (run : Run 2) (s t : Arm64.State)
    (heap : CommonMemory run.a s.mem t.mem) (stack : s.sp = t.sp)
    (pc : t.pc = s.pc+2916)
    (shared : ∀ r : Fin 31, r.val ∉ [0,1,4,8,22] → s.x r = t.x r)
    (vectors : ∀ r : Fin 32, 6 ≤ r.val → s.v r = t.v r)
    (pointer : sourcePointer s = t.x 1) (source : t.x 1 = run.a.source)
    (bound : (t.x 11).toNat ≤ run.a.n)
    (quote : t.v 1 = splat 34) (escape : t.v 2 = splat 92) (lf : t.v 3 = splat 10)
    (short : blockBoundary (t.mem.readLE (t.x 1+t.x 11) 16) < 16)
    (inside : (t.x 11).toNat+blockBoundary (t.mem.readLE (t.x 1+t.x 11) 16) < (t.x 9).toNat) :
    RegisterAgree 0 (execList (ordinaryRun (blockBoundary (t.mem.readLE (t.x 1+t.x 11) 16))++one) s)
      (execList (classify++[vector 4407]++hit) t) ∧
    CommonMemory run.a (execList (ordinaryRun (blockBoundary (t.mem.readLE (t.x 1+t.x 11) 16))++one) s).mem
      (execList (classify++[vector 4407]++hit) t).mem := by
  generalize chosen : blockBoundary (t.mem.readLE (t.x 1+t.x 11) 16) = k at *
  have cursor := shared 11 (by decide)
  have limit := shared 9 (by decide)
  have bytes := quote_bytes run s t heap pointer source cursor bound
  have ordinary : ∀ i, i < k → keepByte (s.mem (sourcePointer s+s.x 11+BitVec.ofNat 64 i)) = true := by
    intro i hi
    have spec := blockBoundary_spec (t.mem.readLE (t.x 1+t.x 11) 16)
    rw [chosen] at spec
    have yes := spec.2.1 i hi
    rw [lane_load _ _ _ (by omega),←bytes i (by omega)] at yes
    exact yes
  have skipped := scalar_skip s k (by rw [cursor,limit]; omega) ordinary
  generalize middleEq : execList (ordinaryRun k) s = middle at *
  have middleNat : (middle.x 11).toNat = (t.x 11).toNat+k := by
    rw [skipped.cursor,cursor]
    exact Lower.add_toNat _ _ (by have := (t.x 9).isLt; omega)
  have guard : middle.x 11 < middle.x 9 := by
    rw [BitVec.lt_def,middleNat,skipped.gp 9 (by decide),limit]
    exact inside
  have hitInside : t.x 11+BitVec.ofNat 64 k < t.x 9 := by
    rw [BitVec.lt_def,Lower.add_toNat _ _ (by have := (t.x 9).isLt; omega)]
    exact inside
  rw [execList_append,middleEq,scalar_one_eq middle guard]
  have hitResult := classify_hit t quote escape lf (by rw [chosen]; exact short) (by rw [chosen]; exact hitInside)
  rw [chosen] at hitResult
  rw [hitResult]
  have frame := classify_frame t
  generalize classifiedEq : execList classify t = classified at *
  have x1 : classified.x 1 = t.x 1 := frame.2.2.2.2.1 1 (by decide) (by decide)
  have x11 : classified.x 11 = t.x 11 := frame.2.2.2.2.1 11 (by decide) (by decide)
  refine ⟨?_,?_⟩
  · apply load_join middle {classified with pc := t.pc+56} (BitVec.ofNat 64 k)
    · exact skipped.stack.trans (stack.trans frame.2.2.1.symm)
    · change middle.pc+32 = (t.pc+56)+BitVec.ofInt 64 (-2940)
      rw [skipped.pc,pc]
      bv_omega
    · change middle.x 11 = classified.x 11+BitVec.ofNat 64 k
      rw [skipped.cursor,cursor,x11]
    · change sourcePointer middle = classified.x 1
      rw [skipped.pointer,pointer,x1]
    · change sourceByte middle = (classified.mem (classified.x 1+(classified.x 11+BitVec.ofNat 64 k))).setWidth 64
      rw [sourceByte,skipped.memory,skipped.pointer,skipped.cursor,frame.1,x1,x11]
      rw [←BitVec.add_assoc,←BitVec.add_assoc]
      exact congrArg (BitVec.setWidth 64) (bytes k short)
    · intro r absent
      have src : r.val ∉ [0,1,4,11,22] := by simp_all
      have old : r.val ∉ [0,1,4,8,22] := by simp_all
      have z : r ≠ 0 := by intro eq; have := congrArg Fin.val eq; simp_all
      have e : r ≠ 8 := by intro eq; have : r.val = 8 := congrArg Fin.val eq; simp_all
      exact (skipped.gp r src).trans ((shared r old).trans (frame.2.2.2.2.1 r z e).symm)
    · intro r high
      change middle.v r = classified.v r
      rw [skipped.vectors,vectors r high]
      exact (frame.2.2.2.2.2 r
        (by intro eq; rw [eq] at high; change 6 ≤ 0 at high; omega)
        (by intro eq; rw [eq] at high; change 6 ≤ 4 at high; omega)
        (by intro eq; rw [eq] at high; change 6 ≤ 5 at high; omega)).symm
  · change CommonMemory run.a middle.mem classified.mem
    rw [skipped.memory,frame.1]
    exact heap

#print axioms common_hit
end SDscan.Split.Quote
