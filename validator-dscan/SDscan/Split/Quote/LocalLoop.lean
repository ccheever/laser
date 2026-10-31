import SDscan.Split.Quote.LocalHit
import SDscan.Split.Quote.Advance

/-! [inferred] A zero-mask block corresponds to sixteen scalar iterations.
The relation at the next block deliberately permits the scalar byte
temporaries and flags to differ, while preserving the loop inputs.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — simulate the physical vector backedge.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure ScanAgree (s t : Arm64.State) : Prop where
  memory : s.mem = t.mem
  stack : s.sp = t.sp
  pc : t.pc = s.pc+2916
  gp : ∀ r : Fin 31, r.val ∉ [0,1,4,8,22] → s.x r = t.x r
  vectors : ∀ r : Fin 32, 6 ≤ r.val → s.v r = t.v r
  pointer : sourcePointer s = t.x 1
  quote : t.v 1 = splat 34
  escape : t.v 2 = splat 92
  lf : t.v 3 = splat 10

theorem classify_advance_more (t : Arm64.State)
    (zero : (execList classify t).x 0 = 0#64)
    (more : t.x 11+16 < t.x 9) :
    execList (classify++advance) t =
      { (execList classify t).writeX 11 (t.x 11+16) with
        flags := quoteFlags (t.x 11+16) (t.x 9),pc := t.pc } := by
  rw [execList_append,zero_advance _ zero,
    (classify_frame t).2.2.2.2.1 11 (by decide) (by decide),
    (classify_frame t).2.2.2.2.1 9 (by decide) (by decide),
    if_pos more,(classify_frame t).2.2.2.1,BitVec.add_sub_cancel]

theorem classify_zero_ordinary (t : Arm64.State)
    (quote : t.v 1 = splat 34) (escape : t.v 2 = splat 92) (lf : t.v 3 = splat 10)
    (zero : (execList classify t).x 0 = 0#64) :
    ∀ i, i < 16 → keepByte (t.mem (t.x 1+t.x 11+BitVec.ofNat 64 i)) = true := by
  have value := classify_mask t quote escape lf
  have all := (mask_zero_iff _).mp (value.symm.trans zero)
  intro i hi
  have byte := all i hi
  rw [lane_load _ _ _ hi] at byte
  exact byte

theorem ScanAgree.more (s t : Arm64.State) (related : ScanAgree s t)
    (zero : (execList classify t).x 0 = 0#64)
    (inside : (t.x 11).toNat+16 < (t.x 9).toNat) :
    ScanAgree (execList (ordinaryRun 16) s) (execList (classify++advance) t) := by
  have cursor := related.gp 11 (by decide)
  have limit := related.gp 9 (by decide)
  have ordinary := classify_zero_ordinary t related.quote related.escape related.lf zero
  have skipped := scalar_skip s 16 (by rw [cursor,limit]; omega) (by
    intro i hi
    simpa only [related.memory,related.pointer,cursor] using ordinary i hi)
  have more : t.x 11+16 < t.x 9 := by
    rw [BitVec.lt_def,show (t.x 11+16).toNat = (t.x 11).toNat+16 from
      Lower.add_toNat _ 16 (by have := (t.x 9).isLt; omega)]
    exact inside
  have frame := classify_frame t
  have advanced := classify_advance_more t zero more
  generalize middleEq : execList (ordinaryRun 16) s = middle at *
  generalize classifiedEq : execList classify t = classified at *
  rw [advanced]
  refine ⟨skipped.memory.trans (related.memory.trans frame.1.symm),
    skipped.stack.trans (related.stack.trans frame.2.2.1.symm),?_,?_,?_,?_,?_,?_,?_⟩
  · change t.pc = middle.pc+2916
    rw [skipped.pc,related.pc]
  · intro r absent
    by_cases eleven : r.val = 11
    · have eq : r = 11 := Fin.ext eleven
      subst r
      change middle.x 11 = t.x 11+16
      rw [skipped.cursor,cursor]
      rfl
    · have src : r.val ∉ [0,1,4,11,22] := by simp_all
      have notZero : r ≠ 0 := by intro eq; apply (by simpa using absent : r.val ≠ 0 ∧ _).1; exact congrArg Fin.val eq
      have notEight : r ≠ 8 := by intro eq; have : r.val = 8 := congrArg Fin.val eq; simp_all
      change middle.x r = if r.val = 11 then _ else classified.x r
      rw [if_neg eleven,skipped.gp r src,related.gp r absent]
      exact (frame.2.2.2.2.1 r notZero notEight).symm
  · intro r high
    change middle.v r = classified.v r
    rw [skipped.vectors,related.vectors r high]
    exact (frame.2.2.2.2.2 r
      (by intro eq; rw [eq] at high; change 6 ≤ 0 at high; omega)
      (by intro eq; rw [eq] at high; change 6 ≤ 4 at high; omega)
      (by intro eq; rw [eq] at high; change 6 ≤ 5 at high; omega)).symm
  · change sourcePointer middle = classified.x 1
    rw [skipped.pointer,related.pointer,frame.2.2.2.2.1 1 (by decide) (by decide)]
  · change classified.v 1 = splat 34
    rw [frame.2.2.2.2.2 1 (by decide) (by decide) (by decide),related.quote]
  · change classified.v 2 = splat 92
    rw [frame.2.2.2.2.2 2 (by decide) (by decide) (by decide),related.escape]
  · change classified.v 3 = splat 10
    rw [frame.2.2.2.2.2 3 (by decide) (by decide) (by decide),related.lf]

#print axioms ScanAgree.more
end SDscan.Split.Quote
